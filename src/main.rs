use clap::Parser;
use msedge_tts::tts::{
    SpeechConfig,
    stream::{SynthesizedResponse, msedge_tts_split},
};
use std::{
    fs,
    io::{self, Read, Write},
};

use crate::pb::get_progress_bar;

mod args;
mod pb;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = args::Args::parse();

    let (content, source) = match args.input {
        Some(path) => (
            fs::read_to_string(&path)?,
            path.to_string_lossy().into_owned(),
        ),
        None => {
            let mut buffer = String::new();
            io::stdin().read_to_string(&mut buffer)?;
            (buffer, "stdin".to_string())
        }
    };

    let total_words = content.split_whitespace().count() as u64;

    let pb = get_progress_bar(&total_words);
    pb.set_message(source);

    let config = SpeechConfig {
        voice_name: "en-US-AndrewNeural".into(),
        audio_format: "audio-24khz-48kbitrate-mono-mp3".into(),
        pitch: 0,
        rate: 0,
        volume: 0,
    };

    let (mut sender, mut reader) = msedge_tts_split()?;
    let mut file = fs::File::create(&args.out)?;

    sender.send(&content, &config)?;
    while reader.can_read() {
        match reader.read()? {
            Some(SynthesizedResponse::AudioBytes(bytes)) => {
                file.write_all(&bytes)?;
            }
            Some(SynthesizedResponse::AudioMetadata(metadata)) => {
                let word_count = metadata
                    .iter()
                    .filter(|m| m.metadata_type.as_deref() == Some("WordBoundary"))
                    .count() as u64;
                pb.inc(word_count);
            }
            None => {}
        }
    }

    pb.finish_and_clear();

    println!("Saved as {}", args.out);
    Ok(())
}
