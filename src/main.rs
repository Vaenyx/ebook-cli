use clap::Parser;
use msedge_tts::tts::{SpeechConfig, client::connect};
use std::{
    fs,
    io::{self, Read},
};

mod args;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = args::Args::parse();

    let content = match args.input {
        Some(path) => fs::read_to_string(path)?,
        None => {
            let mut buffer = String::new();
            io::stdin().read_to_string(&mut buffer)?;
            buffer
        }
    };

    let config = SpeechConfig {
        voice_name: "en-US-AndrewNeural".into(),
        audio_format: "audio-24khz-48kbitrate-mono-mp3".into(),
        pitch: 0,
        rate: 0,
        volume: 0,
    };

    let mut tts = connect()?;

    let audio = tts.synthesize(&content, &config)?;

    std::fs::write(&args.out, &audio.audio_bytes)?;

    Ok(())
}
