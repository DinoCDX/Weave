use glam::Vec3;

use crate::mesh::{Mesh, Vertex};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BakeOptions {
    pub rays: u32,
    pub max_distance: f32,
}

impl Default for BakeOptions {
    fn default() -> Self {
        Self {
            rays: 64,
            max_distance: 1.5,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Triangle {
    pub(crate) a: Vec3,
    pub(crate) b: Vec3,
    pub(crate) c: Vec3,
}

#[derive(Clone, Copy, Debug)]
struct Node {
    min: Vec3,
    max: Vec3,
    left: u32,
    right: u32,
    first: u32,
    count: u32,
}

pub(crate) struct Bvh {
    triangles: Vec<Triangle>,
    nodes: Vec<Node>,
}

const LEAF_SIZE: usize = 4;
const EPSILON: f32 = 1e-7;

impl Bvh {
    pub(crate) fn new(mut triangles: Vec<Triangle>) -> Self {
        let mut order: Vec<u32> = (0..triangles.len() as u32).collect();
        let mut nodes = Vec::new();
        if !triangles.is_empty() {
            build(&triangles, &mut order, 0, triangles.len(), &mut nodes);
        }
        triangles = order.iter().map(|&i| triangles[i as usize]).collect();
        Self { triangles, nodes }
    }

    pub(crate) fn closest_hit(&self, origin: Vec3, direction: Vec3, max_t: f32) -> Option<f32> {
        if self.nodes.is_empty() {
            return None;
        }
        let inverse = Vec3::ONE / direction;
        let mut best = max_t;
        let mut found = None;
        let mut stack = [0u32; 64];
        let mut depth = 1;
        stack[0] = 0;
        while depth > 0 {
            depth -= 1;
            let node = self.nodes[stack[depth] as usize];
            if !slab(&node, origin, inverse, best) {
                continue;
            }
            if node.count > 0 {
                for triangle in
                    &self.triangles[node.first as usize..(node.first + node.count) as usize]
                {
                    if let Some(t) =
                        intersect(triangle, origin, direction).filter(|&t| t > EPSILON && t <= best)
                    {
                        best = t;
                        found = Some(t);
                    }
                }
            } else {
                stack[depth] = node.left;
                stack[depth + 1] = node.right;
                depth += 2;
            }
        }
        found
    }
}

fn build(
    triangles: &[Triangle],
    order: &mut [u32],
    start: usize,
    end: usize,
    nodes: &mut Vec<Node>,
) -> u32 {
    let mut min = Vec3::splat(f32::MAX);
    let mut max = Vec3::splat(f32::MIN);
    let mut cmin = Vec3::splat(f32::MAX);
    let mut cmax = Vec3::splat(f32::MIN);
    for &index in &order[start..end] {
        let t = triangles[index as usize];
        min = min.min(t.a).min(t.b).min(t.c);
        max = max.max(t.a).max(t.b).max(t.c);
        let centroid = (t.a + t.b + t.c) / 3.0;
        cmin = cmin.min(centroid);
        cmax = cmax.max(centroid);
    }
    let index = nodes.len() as u32;
    let count = end - start;
    let extent = cmax - cmin;
    if count <= LEAF_SIZE || extent.max_element() <= 0.0 {
        nodes.push(Node {
            min,
            max,
            left: 0,
            right: 0,
            first: start as u32,
            count: count as u32,
        });
        return index;
    }
    let axis = if extent.x >= extent.y && extent.x >= extent.z {
        0
    } else if extent.y >= extent.z {
        1
    } else {
        2
    };
    let mid = start + count / 2;
    let key = |i: &u32| {
        let t = triangles[*i as usize];
        ((t.a + t.b + t.c) / 3.0)[axis]
    };
    order[start..end].select_nth_unstable_by(count / 2, |a, b| key(a).total_cmp(&key(b)));
    nodes.push(Node {
        min,
        max,
        left: 0,
        right: 0,
        first: 0,
        count: 0,
    });
    let left = build(triangles, order, start, mid, nodes);
    let right = build(triangles, order, mid, end, nodes);
    nodes[index as usize].left = left;
    nodes[index as usize].right = right;
    index
}

fn slab(node: &Node, origin: Vec3, inverse: Vec3, max_t: f32) -> bool {
    let t1 = (node.min - origin) * inverse;
    let t2 = (node.max - origin) * inverse;
    let near = t1.min(t2).max_element().max(0.0);
    let far = t1.max(t2).min_element().min(max_t);
    near <= far
}

fn intersect(triangle: &Triangle, origin: Vec3, direction: Vec3) -> Option<f32> {
    let e1 = triangle.b - triangle.a;
    let e2 = triangle.c - triangle.a;
    let p = direction.cross(e2);
    let determinant = e1.dot(p);
    if determinant.abs() < 1e-12 {
        return None;
    }
    let inverse = 1.0 / determinant;
    let s = origin - triangle.a;
    let u = s.dot(p) * inverse;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = s.cross(e1);
    let v = direction.dot(q) * inverse;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    Some(e2.dot(q) * inverse)
}

fn tangent_frame(normal: Vec3) -> (Vec3, Vec3) {
    let helper = if normal.x.abs() < 0.9 {
        Vec3::X
    } else {
        Vec3::Y
    };
    let tangent = normal.cross(helper).normalize();
    let bitangent = normal.cross(tangent);
    (tangent, bitangent)
}

fn fraction(value: u32) -> f32 {
    let mixed = value.wrapping_mul(0x9E37_79B9) ^ (value >> 13);
    (mixed.wrapping_mul(0x85EB_CA6B) as f32) / (u32::MAX as f32)
}

impl Mesh {
    pub fn with_baked_occlusion(self, options: BakeOptions) -> Self {
        let (index_triples, _) = self.indices.as_chunks::<3>();
        let triangles: Vec<Triangle> = index_triples
            .iter()
            .map(|c| Triangle {
                a: Vec3::from_array(self.vertices[c[0] as usize].position),
                b: Vec3::from_array(self.vertices[c[1] as usize].position),
                c: Vec3::from_array(self.vertices[c[2] as usize].position),
            })
            .collect();
        let bvh = Bvh::new(triangles);
        let rays = options.rays.max(1);
        let epsilon = options.max_distance * 1e-3;
        let vertices: Vec<Vertex> = self
            .vertices
            .iter()
            .enumerate()
            .map(|(index, vertex)| {
                let normal = Vec3::from_array(vertex.normal).normalize_or_zero();
                if normal == Vec3::ZERO {
                    return *vertex;
                }
                let position = Vec3::from_array(vertex.position);
                let origin = position + normal * epsilon;
                let (tangent, bitangent) = tangent_frame(normal);
                let rotation = fraction(index as u32) * std::f32::consts::TAU;
                let mut visibility = 0.0f32;
                for k in 0..rays {
                    let u1 = (k as f32 + 0.5) / rays as f32;
                    let u2 = (k as f32 * 0.618_034 + rotation / std::f32::consts::TAU).fract();
                    let radius = (1.0 - u1).sqrt();
                    let phi = u2 * std::f32::consts::TAU;
                    let local = Vec3::new(radius * phi.cos(), radius * phi.sin(), u1.sqrt());
                    let direction = (tangent * local.x + bitangent * local.y + normal * local.z)
                        .normalize_or_zero();
                    if direction == Vec3::ZERO {
                        continue;
                    }
                    let ray_visibility =
                        match bvh.closest_hit(origin, direction, options.max_distance) {
                            None => 1.0,
                            Some(t) => {
                                let fraction = (t / options.max_distance).clamp(0.0, 1.0);
                                fraction * fraction
                            }
                        };
                    visibility += ray_visibility;
                }
                Vertex {
                    position: vertex.position,
                    normal: vertex.normal,
                    ao: visibility / rays as f32,
                }
            })
            .collect();
        Mesh::finish(vertices, self.indices)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Lcg(u64);

    impl Lcg {
        fn next(&mut self) -> f32 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            ((self.0 >> 40) as f32) / ((1u64 << 24) as f32)
        }

        fn point(&mut self, span: f32) -> Vec3 {
            Vec3::new(
                (self.next() * 2.0 - 1.0) * span,
                (self.next() * 2.0 - 1.0) * span,
                (self.next() * 2.0 - 1.0) * span,
            )
        }
    }

    fn brute_force(triangles: &[Triangle], origin: Vec3, direction: Vec3, max_t: f32) -> bool {
        triangles
            .iter()
            .any(|t| intersect(t, origin, direction).is_some_and(|t| t > EPSILON && t <= max_t))
    }

    #[test]
    fn the_bvh_answers_exactly_like_a_brute_force_search() {
        let mut random = Lcg(7);
        let triangles: Vec<Triangle> = (0..300)
            .map(|_| Triangle {
                a: random.point(2.0),
                b: random.point(2.0),
                c: random.point(2.0),
            })
            .collect();
        let bvh = Bvh::new(triangles.clone());
        for _ in 0..800 {
            let origin = random.point(3.0);
            let direction = random.point(1.0).normalize_or_zero();
            if direction == Vec3::ZERO {
                continue;
            }
            let max_t = random.next() * 4.0 + 0.1;
            assert_eq!(
                bvh.closest_hit(origin, direction, max_t).is_some(),
                brute_force(&triangles, origin, direction, max_t),
                "origin {origin:?} direction {direction:?} max {max_t}"
            );
        }
    }

    #[test]
    fn an_open_floor_is_fully_unoccluded() {
        let vertices = vec![
            Vertex {
                position: [-1.0, 0.0, -1.0],
                normal: [0.0, 1.0, 0.0],
                ao: 1.0,
            },
            Vertex {
                position: [1.0, 0.0, -1.0],
                normal: [0.0, 1.0, 0.0],
                ao: 1.0,
            },
            Vertex {
                position: [1.0, 0.0, 1.0],
                normal: [0.0, 1.0, 0.0],
                ao: 1.0,
            },
            Vertex {
                position: [-1.0, 0.0, 1.0],
                normal: [0.0, 1.0, 0.0],
                ao: 1.0,
            },
        ];
        let baked = Mesh::finish(vertices, vec![0, 1, 2, 0, 2, 3])
            .with_baked_occlusion(BakeOptions::default());
        assert!(baked.vertices.iter().all(|v| v.ao == 1.0));
    }

    #[test]
    fn closer_occluders_darken_more_than_distant_ones() {
        let up = [0.0, 1.0, 0.0];
        let flat = |x: f32, z: f32| Vertex {
            position: [x, 0.0, z],
            normal: up,
            ao: 1.0,
        };
        let wall = |z: f32, y: f32| Vertex {
            position: [1.0, y, z],
            normal: [-1.0, 0.0, 0.0],
            ao: 1.0,
        };
        let vertices = vec![
            flat(0.9, -1.0),
            flat(0.9, 1.0),
            flat(0.3, -1.0),
            flat(0.3, 1.0),
            flat(-1.9, -1.0),
            flat(-1.9, 1.0),
            wall(-2.0, 0.0),
            wall(2.0, 0.0),
            wall(2.0, 3.0),
            wall(-2.0, 3.0),
        ];
        let indices = vec![0, 1, 3, 0, 3, 2, 6, 7, 8, 6, 8, 9];
        let baked = Mesh::finish(vertices, indices).with_baked_occlusion(BakeOptions {
            rays: 256,
            max_distance: 3.0,
        });
        let near = baked.vertices[0].ao;
        let middle = baked.vertices[2].ao;
        let far = baked.vertices[4].ao;
        assert!(
            near < middle,
            "near {near} should be darker than middle {middle}"
        );
        assert!(
            middle < far,
            "middle {middle} should be darker than far {far}"
        );
        assert!(far < 1.0);
    }

    #[test]
    fn a_wall_darkens_the_floor_near_it_and_not_the_floor_far_away() {
        let up = [0.0, 1.0, 0.0];
        let vertices = vec![
            Vertex {
                position: [-1.9, 0.0, -1.0],
                normal: up,
                ao: 1.0,
            },
            Vertex {
                position: [0.9, 0.0, -1.0],
                normal: up,
                ao: 1.0,
            },
            Vertex {
                position: [0.9, 0.0, 1.0],
                normal: up,
                ao: 1.0,
            },
            Vertex {
                position: [-1.9, 0.0, 1.0],
                normal: up,
                ao: 1.0,
            },
            Vertex {
                position: [1.0, 0.0, -2.0],
                normal: [-1.0, 0.0, 0.0],
                ao: 1.0,
            },
            Vertex {
                position: [1.0, 0.0, 2.0],
                normal: [-1.0, 0.0, 0.0],
                ao: 1.0,
            },
            Vertex {
                position: [1.0, 3.0, 2.0],
                normal: [-1.0, 0.0, 0.0],
                ao: 1.0,
            },
            Vertex {
                position: [1.0, 3.0, -2.0],
                normal: [-1.0, 0.0, 0.0],
                ao: 1.0,
            },
        ];
        let indices = vec![0, 1, 2, 0, 2, 3, 4, 5, 6, 4, 6, 7];
        let options = BakeOptions {
            rays: 128,
            max_distance: 1.0,
        };
        let baked = Mesh::finish(vertices, indices).with_baked_occlusion(options);
        let far = baked.vertices[0].ao;
        let near = baked.vertices[1].ao;
        assert_eq!(far, 1.0, "the far floor vertex is out of the wall's reach");
        assert!(near < 0.9, "the floor next to the wall is occluded: {near}");
        assert!(baked.vertices.iter().all(|v| (0.0..=1.0).contains(&v.ao)));
    }
}
