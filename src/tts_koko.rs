use ndarray_npy::NpzWriter;
use ndarray::Array3;
use ndarray_npy::NpzReader;
use core::str;
use std::fs::File;
use bincode::{config::standard, decode_from_slice, encode_to_vec};
use std::collections::HashMap;
use tokio::fs::{read, write};

pub struct TTSKoko;

impl TTSKoko {
    /// 过滤voices文件，只保留指定的voice names，并保存为新的npz文件
    /// 
    /// # Arguments
    /// * `input_voices_path` - 输入的voices文件路径
    /// * `output_voices_path` - 输出的voices文件路径
    /// * `selected_voices` - 要保留的voice名称列表
    /// 
    /// # Returns
    /// * `Result<(), Box<dyn std::error::Error>>` - 成功返回Ok，失败返回错误信息
    pub fn filter_voices(
        input_voices_path: &str,
        output_voices_path: &str,
        selected_voices: &[&str],
    ) -> Result<(), Box<dyn std::error::Error>> {
        // 读取原始voices文件
        let mut npz_reader = NpzReader::new(File::open(input_voices_path)?)?;
        
        // 获取所有可用的voice names
        let all_voices = npz_reader.names()?;
        
        // 创建输出文件的writer
        let output_file = File::create(output_voices_path)?;
        let mut npz_writer = NpzWriter::new(output_file);
        
        // 统计成功保存的voices数量
        let mut saved_count = 0;
        let mut not_found_voices = Vec::new();
        
        // 遍历选定的voices
        for &voice_name in selected_voices {
            if all_voices.contains(&voice_name.to_string()) {
                // 读取voice数据
                let voice_data: Array3<f32> = npz_reader.by_name(voice_name)?;
                
                // 写入到新文件
                npz_writer.add_array(voice_name, &voice_data)?;
                saved_count += 1;
                
                tracing::info!("✓ Saved voice: {}", voice_name);
            } else {
                not_found_voices.push(voice_name);
                tracing::warn!("✗ Voice not found: {}", voice_name);
            }
        }
        
        // 完成写入
        npz_writer.finish()?;
        
        // 输出统计信息
        tracing::info!("==========================================");
        tracing::info!("Voice filtering completed:");
        tracing::info!("- Total requested: {}", selected_voices.len());
        tracing::info!("- Successfully saved: {}", saved_count);
        tracing::info!("- Not found: {}", not_found_voices.len());
        if !not_found_voices.is_empty() {
            tracing::info!("- Missing voices: {:?}", not_found_voices);
        }
        tracing::info!("- Output file: {}", output_voices_path);
        tracing::info!("==========================================");
        
        Ok(())
    }
    
    /// 列出voices文件中所有可用的voice names
    /// 
    /// # Arguments
    /// * `voices_path` - voices文件路径
    /// 
    /// # Returns
    /// * `Result<Vec<String>, Box<dyn std::error::Error>>` - 成功返回voice名称列表
    pub fn list_available_voices(voices_path: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let mut npz = NpzReader::new(File::open(voices_path)?)?;
        let mut voices = npz.names()?;
        voices.sort();
        Ok(voices)
    }
    
    /// 按前缀过滤voices（如只保留中文女声"zf"开头的voices）
    /// 
    /// # Arguments
    /// * `input_voices_path` - 输入的voices文件路径
    /// * `output_voices_path` - 输出的voices文件路径
    /// * `prefixes` - 要保留的voice前缀列表（如 &["zf", "zm"]）
    /// 
    /// # Returns
    /// * `Result<(), Box<dyn std::error::Error>>` - 成功返回Ok，失败返回错误信息
    pub fn filter_voices_by_prefix(
        input_voices_path: &str,
        output_voices_path: &str,
        prefixes: &[&str],
    ) -> Result<(), Box<dyn std::error::Error>> {
        // 获取所有可用voices
        let all_voices = Self::list_available_voices(input_voices_path)?;
        
        // 过滤出匹配前缀的voices
        let selected_voices: Vec<&str> = all_voices
            .iter()
            .filter(|voice| {
                prefixes.iter().any(|prefix| voice.starts_with(prefix))
            })
            .map(|s| s.as_str())
            .collect();
        
        tracing::info!("Found {} voices matching prefixes {:?}", selected_voices.len(), prefixes);
        
        // 调用主要的过滤方法
        Self::filter_voices(input_voices_path, output_voices_path, &selected_voices)
    }

    /// 过滤bincode格式的voices文件，只保留指定的voice names，并保存为新的bincode文件
    /// 
    /// # Arguments
    /// * `input_voices_path` - 输入的voices文件路径
    /// * `output_voices_path` - 输出的voices文件路径
    /// * `selected_voices` - 要保留的voice名称列表
    /// 
    /// # Returns
    /// * `Result<(), Box<dyn std::error::Error>>` - 成功返回Ok，失败返回错误信息
    pub async fn filter_voices_bincode(
        input_voices_path: &str,
        output_voices_path: &str,
        selected_voices: &[&str],
    ) -> Result<(), Box<dyn std::error::Error>> {
        // 读取原始voices文件
        let voices_data = read(input_voices_path).await?;
        
        // 解码bincode格式的数据
        let (all_voices, _): (HashMap<String, Vec<Vec<Vec<f32>>>>, _) = 
            decode_from_slice(&voices_data, standard())?;
        
        // 创建过滤后的HashMap
        let mut filtered_voices: HashMap<String, Vec<Vec<Vec<f32>>>> = HashMap::new();
        
        // 统计信息
        let mut saved_count = 0;
        let mut not_found_voices = Vec::new();
        
        // 遍历选定的voices
        for &voice_name in selected_voices {
            if let Some(voice_data) = all_voices.get(voice_name) {
                filtered_voices.insert(voice_name.to_string(), voice_data.clone());
                saved_count += 1;
                tracing::info!("✓ Saved voice: {}", voice_name);
            } else {
                not_found_voices.push(voice_name);
                tracing::warn!("✗ Voice not found: {}", voice_name);
            }
        }
        
        // 编码为bincode格式
        let encoded_data = encode_to_vec(&filtered_voices, standard())?;
        
        // 写入到新文件
        write(output_voices_path, encoded_data).await?;
        
        // 输出统计信息
        tracing::info!("==========================================");
        tracing::info!("Bincode voice filtering completed:");
        tracing::info!("- Total requested: {}", selected_voices.len());
        tracing::info!("- Successfully saved: {}", saved_count);
        tracing::info!("- Not found: {}", not_found_voices.len());
        if !not_found_voices.is_empty() {
            tracing::info!("- Missing voices: {:?}", not_found_voices);
        }
        tracing::info!("- Output file: {}", output_voices_path);
        tracing::info!("==========================================");
        
        Ok(())
    }
    
    /// 列出bincode格式voices文件中所有可用的voice names
    /// 
    /// # Arguments
    /// * `voices_path` - voices文件路径
    /// 
    /// # Returns
    /// * `Result<Vec<String>, Box<dyn std::error::Error>>` - 成功返回voice名称列表
    pub async fn list_available_voices_bincode(
        voices_path: &str
    ) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let voices_data = read(voices_path).await?;
        let (voices, _): (HashMap<String, Vec<Vec<Vec<f32>>>>, _) = 
            decode_from_slice(&voices_data, standard())?;
        
        let mut voice_names: Vec<String> = voices.keys().cloned().collect();
        voice_names.sort();
        Ok(voice_names)
    }
    
    /// 按前缀过滤bincode格式的voices（如只保留中文女声"zf"开头的voices）
    /// 
    /// # Arguments
    /// * `input_voices_path` - 输入的voices文件路径
    /// * `output_voices_path` - 输出的voices文件路径
    /// * `prefixes` - 要保留的voice前缀列表（如 &["zf", "zm"]）
    /// 
    /// # Returns
    /// * `Result<(), Box<dyn std::error::Error>>` - 成功返回Ok，失败返回错误信息
    pub async fn filter_voices_bincode_by_prefix(
        input_voices_path: &str,
        output_voices_path: &str,
        prefixes: &[&str],
    ) -> Result<(), Box<dyn std::error::Error>> {
        // 获取所有可用voices
        let all_voices = Self::list_available_voices_bincode(input_voices_path).await?;
        
        // 过滤出匹配前缀的voices
        let selected_voices: Vec<&str> = all_voices
            .iter()
            .filter(|voice| {
                prefixes.iter().any(|prefix| voice.starts_with(prefix))
            })
            .map(|s| s.as_str())
            .collect();
        
        tracing::info!("Found {} voices matching prefixes {:?}", selected_voices.len(), prefixes);
        
        // 调用主要的过滤方法
        Self::filter_voices_bincode(input_voices_path, output_voices_path, &selected_voices).await
    }
    
    /// 从bincode格式文件直接加载voices数据到内存（同步版本）
    /// 
    /// # Arguments
    /// * `voices_path` - voices文件路径
    /// 
    /// # Returns
    /// * `Result<HashMap<String, Vec<Vec<Vec<f32>>>>, Box<dyn std::error::Error>>` - 成功返回voices数据
    pub fn load_voices_bincode_sync(
        voices_path: &str
    ) -> Result<HashMap<String, Vec<Vec<Vec<f32>>>>, Box<dyn std::error::Error>> {
        let voices_data = std::fs::read(voices_path)?;
        let (voices, _): (HashMap<String, Vec<Vec<Vec<f32>>>>, _) = 
            decode_from_slice(&voices_data, standard())?;
        Ok(voices)
    }
}