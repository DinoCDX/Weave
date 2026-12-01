use crate::component::Value;

const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const PRIME: u64 = 0x0000_0100_0000_01b3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StateHasher {
    state: u64,
}

impl Default for StateHasher {
    fn default() -> Self {
        Self::new()
    }
}

impl StateHasher {
    pub const fn new() -> Self {
        Self { state: OFFSET }
    }

    pub fn bytes(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.state ^= u64::from(byte);
            self.state = self.state.wrapping_mul(PRIME);
        }
    }

    pub fn u64(&mut self, value: u64) {
        self.bytes(&value.to_le_bytes());
    }

    pub fn u32(&mut self, value: u32) {
        self.bytes(&value.to_le_bytes());
    }

    pub fn f32(&mut self, value: f32) {
        self.u32(value.to_bits());
    }

    pub fn f64(&mut self, value: f64) {
        self.u64(value.to_bits());
    }

    pub fn bool(&mut self, value: bool) {
        self.bytes(&[u8::from(value)]);
    }

    pub fn str(&mut self, value: &str) {
        self.u64(value.len() as u64);
        self.bytes(value.as_bytes());
    }

    pub fn value(&mut self, value: &Value) {
        match value {
            Value::Nothing => self.bytes(&[0]),
            Value::Bool(v) => {
                self.bytes(&[1]);
                self.bool(*v);
            }
            Value::Int(v) => {
                self.bytes(&[2]);
                self.u64(*v as u64);
            }
            Value::Float(v) => {
                self.bytes(&[3]);
                self.f32(*v);
            }
            Value::Double(v) => {
                self.bytes(&[4]);
                self.f64(*v);
            }
            Value::Text(v) => {
                self.bytes(&[5]);
                self.str(v);
            }
            Value::Floats(v) => {
                self.bytes(&[6]);
                self.u64(v.len() as u64);
                for f in v {
                    self.f32(*f);
                }
            }
            Value::TextList(v) => {
                self.bytes(&[7]);
                self.u64(v.len() as u64);
                for t in v {
                    self.str(t);
                }
            }
        }
    }

    pub fn finish(self) -> u64 {
        self.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fnv1a_matches_the_published_test_vectors() {
        assert_eq!(StateHasher::new().finish(), 0xcbf2_9ce4_8422_2325);
        let mut a = StateHasher::new();
        a.bytes(b"a");
        assert_eq!(a.finish(), 0xaf63_dc4c_8601_ec8c);
    }

    #[test]
    fn strings_are_length_prefixed_so_concatenations_cannot_collide() {
        let mut one = StateHasher::new();
        one.str("ab");
        one.str("c");
        let mut two = StateHasher::new();
        two.str("a");
        two.str("bc");
        assert_ne!(one.finish(), two.finish());
    }

    #[test]
    fn floats_hash_by_bit_pattern() {
        let mut positive = StateHasher::new();
        positive.f32(0.0);
        let mut negative = StateHasher::new();
        negative.f32(-0.0);
        assert_ne!(positive.finish(), negative.finish());
    }
}
