use clap::Parser;
use msedge_tts::tts::{
    SpeechConfig,
    stream::{SynthesizedResponse, msedge_tts_split},
};
use std::{
    fs,
    io::{self, Read, Write},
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

    let (mut sender, mut reader) = msedge_tts_split()?;
    let mut file = fs::File::create(&args.out)?;

    sender.send(&content, &config)?;

    while reader.can_read() {
        match reader.read()? {
            Some(SynthesizedResponse::AudioBytes(bytes)) => {
                file.write_all(&bytes)?;
            }
            Some(SynthesizedResponse::AudioMetadata(_metadata)) => {}
            None => {}
        }
    }

    Ok(())
}
