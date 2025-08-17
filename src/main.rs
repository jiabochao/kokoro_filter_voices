use crate::tts_koko::TTSKoko;

mod tts_koko;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Hello, world!");
    let selected_voices = &["af_sarah", "af_nicole", "zf_xiaoyi", "zf_xiaoxiao", "zm_yunyang"];
    TTSKoko::filter_voices(
        "voices-v1.0.npz",
        "filtered_voices.npz", 
        selected_voices
    )?;

    // 示例1: 过滤bincode格式的voices文件
    let selected_voices = &["af_sarah", "af_nicole", "zf_xiaoyi", "zf_xiaoxiao", "zm_yunyang"];
    TTSKoko::filter_voices_bincode(
        "voices-v1.0.bin",
        "filtered_voices.bin", 
        selected_voices
    ).await?;
    Ok(())
}
