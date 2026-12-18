use jni::objects::JClass;
use jni::sys::{jbyteArray, jfloat, jint};
use jni::JNIEnv;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[no_mangle]
pub extern "system" fn Java_org_lineageos_recorder_RustCore_buildWavHeader(
    env: JNIEnv,
    _class: JClass,
    sample_rate: jint,
    channels: jint,
) -> jbyteArray {
    let bytes = catch_unwind(AssertUnwindSafe(|| {
        let ch = if channels <= 1 { 1i16 } else { 2i16 };
        let sr = sample_rate.max(8000);
        let byte_rate = sr.saturating_mul(ch as i32).saturating_mul(2);
        let block_align = ch.saturating_mul(2);

        let mut h = [0u8; 44];
        h[0..4].copy_from_slice(b"RIFF");
        h[4..8].copy_from_slice(&0i32.to_le_bytes()); // Placeholder file size
        h[8..12].copy_from_slice(b"WAVE");
        h[12..16].copy_from_slice(b"fmt ");
        h[16..20].copy_from_slice(&16i32.to_le_bytes()); // Sub-chunk size (PCM)
        h[20..22].copy_from_slice(&1i16.to_le_bytes());  // Audio format (PCM)
        h[22..24].copy_from_slice(&ch.to_le_bytes());
        h[24..28].copy_from_slice(&sr.to_le_bytes());
        h[28..32].copy_from_slice(&byte_rate.to_le_bytes());
        h[32..34].copy_from_slice(&block_align.to_le_bytes());
        h[34..36].copy_from_slice(&16i16.to_le_bytes()); // Bits per sample
        h[36..40].copy_from_slice(b"data");
        h[40..44].copy_from_slice(&0i32.to_le_bytes()); // Placeholder data size
        h
    }))
    .unwrap_or([0u8; 44]);

    match env.new_byte_array(44) {
        Ok(arr) => {
            let signed: [i8; 44] = unsafe { std::mem::transmute(bytes) };
            let _ = env.set_byte_array_region(&arr, 0, &signed);
            arr.into_raw()
        }
        Err(_) => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub extern "system" fn Java_org_lineageos_recorder_RustCore_normalizeAmplitude(
    _env: JNIEnv,
    _class: JClass,
    raw_amplitude: jint,
    max_audio_value: jfloat,
    idle_amplitude: jfloat,
) -> jfloat {
    catch_unwind(AssertUnwindSafe(|| {
        let denom = if max_audio_value <= 0.0 { 1.0 } else { max_audio_value };
        let norm = (raw_amplitude.max(0) as f32) / denom;
        norm.min(idle_amplitude)
    }))
    .unwrap_or(idle_amplitude)
}
