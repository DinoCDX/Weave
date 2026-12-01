use super::*;

pub(crate) fn write_value(w: &mut Writer, value: &Value) {
    match value {
        Value::Nothing => w.u8(0),
        Value::Bool(v) => {
            w.u8(1);
            w.u8(u8::from(*v));
        }
        Value::Int(v) => {
            w.u8(2);
            w.signed(*v);
        }
        Value::Float(v) => {
            w.u8(3);
            w.f32(*v);
        }
        Value::Double(v) => {
            w.u8(4);
            w.f64(*v);
        }
        Value::Text(v) => {
            w.u8(5);
            w.bytes(v.as_bytes());
        }
        Value::Floats(v) => {
            w.u8(6);
            w.varint(v.len() as u64);
            for &x in v {
                w.f32(x);
            }
        }
        Value::TextList(v) => {
            w.u8(7);
            w.varint(v.len() as u64);
            for item in v {
                w.bytes(item.as_bytes());
            }
        }
    }
}

pub(crate) const TRANSFORM_TRANSLATED: u8 = 1;

pub(crate) const TRANSFORM_ROTATED: u8 = 2;

pub(crate) const TRANSFORM_SCALED: u8 = 4;

pub(crate) const TRANSFORM_KNOWN: u8 = TRANSFORM_TRANSLATED | TRANSFORM_ROTATED | TRANSFORM_SCALED;

pub(crate) const IDENTITY_ROTATION: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

pub(crate) const UNIT_SCALE: [f32; 3] = [1.0; 3];

pub(crate) fn bits_equal(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

pub(crate) fn write_transform(w: &mut Writer, transform: &Transform) {
    let mut flags = 0u8;
    if !bits_equal(&transform.translation, &[0.0; 3]) {
        flags |= TRANSFORM_TRANSLATED;
    }
    if !bits_equal(&transform.rotation, &IDENTITY_ROTATION) {
        flags |= TRANSFORM_ROTATED;
    }
    if !bits_equal(&transform.scale, &UNIT_SCALE) {
        flags |= TRANSFORM_SCALED;
    }
    w.u8(flags);
    if flags & TRANSFORM_TRANSLATED != 0 {
        for value in transform.translation {
            w.f32(value);
        }
    }
    if flags & TRANSFORM_ROTATED != 0 {
        for value in transform.rotation {
            w.f32(value);
        }
    }
    if flags & TRANSFORM_SCALED != 0 {
        for value in transform.scale {
            w.f32(value);
        }
    }
}

pub(crate) fn read_transform(r: &mut Reader<'_>) -> Result<Transform, CodecError> {
    let offset = r.offset();
    let flags = r.u8()?;
    if flags & !TRANSFORM_KNOWN != 0 {
        return Err(CodecError {
            offset,
            reason: format!("unknown transform flags {flags:#04x}"),
        });
    }
    let mut transform = Transform {
        translation: [0.0; 3],
        rotation: IDENTITY_ROTATION,
        scale: UNIT_SCALE,
    };
    if flags & TRANSFORM_TRANSLATED != 0 {
        for slot in &mut transform.translation {
            *slot = r.f32()?;
        }
    }
    if flags & TRANSFORM_ROTATED != 0 {
        for slot in &mut transform.rotation {
            *slot = r.f32()?;
        }
    }
    if flags & TRANSFORM_SCALED != 0 {
        for slot in &mut transform.scale {
            *slot = r.f32()?;
        }
    }
    Ok(transform)
}

pub(crate) fn read_text(r: &mut Reader<'_>) -> Result<String, CodecError> {
    let offset = r.offset();
    let bytes = r.bytes()?;
    String::from_utf8(bytes.to_vec()).map_err(|_| CodecError {
        offset,
        reason: "text is not valid UTF-8".to_owned(),
    })
}

pub(crate) fn read_value(r: &mut Reader<'_>) -> Result<Value, CodecError> {
    let offset = r.offset();
    Ok(match r.u8()? {
        0 => Value::Nothing,
        1 => match r.u8()? {
            0 => Value::Bool(false),
            1 => Value::Bool(true),
            other => {
                return Err(CodecError {
                    offset,
                    reason: format!("{other} is not a bool"),
                });
            }
        },
        2 => Value::Int(r.signed()?),
        3 => Value::Float(r.f32()?),
        4 => Value::Double(r.f64()?),
        5 => Value::Text(read_text(r)?),
        6 => {
            let count = r.count(1 << 24)?;
            let mut out = Vec::with_capacity(count.min(4096));
            for _ in 0..count {
                out.push(r.f32()?);
            }
            Value::Floats(out)
        }
        7 => {
            let count = r.count(1 << 20)?;
            let mut out = Vec::with_capacity(count.min(4096));
            for _ in 0..count {
                out.push(read_text(r)?);
            }
            Value::TextList(out)
        }
        other => {
            return Err(CodecError {
                offset,
                reason: format!("unknown value type {other}"),
            });
        }
    })
}

pub(crate) fn string_at(
    strings: &[String],
    index: u64,
    offset: usize,
) -> Result<String, CodecError> {
    strings.get(index as usize).cloned().ok_or(CodecError {
        offset,
        reason: format!("string {index} does not exist"),
    })
}
