use rodio::{OutputStream, Sink, Source};
use std::io::{self, BufRead, BufReader};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

fn create_machine_sound() -> impl Source<Item = f32> + Send + 'static {
    rodio::source::SineWave::new(220.0)
        .amplify(0.3)
        .mix(rodio::source::SineWave::new(1000.0).amplify(0.1))
        .take_duration(Duration::from_secs(3600))
}

fn create_error_sound() -> impl Source<Item = f32> + Send + 'static {
    rodio::source::SineWave::new(800.0)
        .fade_in(Duration::from_millis(50))
        .amplify(0.5)
        .take_duration(Duration::from_millis(500))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (_stream, stream_handle) = OutputStream::try_default()?;
    let sink = Sink::try_new(&stream_handle)?;
    
    let running = Arc::new(AtomicBool::new(true));
    let running_clone = running.clone();
    
    let audio_thread = thread::spawn(move || {
        sink.append(create_machine_sound());
        sink.play();
        
        while running_clone.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(100));
        }
        
        sink.stop();
    });
    
    let stdin = io::stdin();
    let reader = BufReader::new(stdin);
    let mut has_error = false;
    
    for line in reader.lines() {
        match line {
            Ok(content) => {
                print!("{}\n", content);
            }
            Err(_) => {
                has_error = true;
                break;
            }
        }
    }
    
    running.store(false, Ordering::Relaxed);
    audio_thread.join().unwrap();
    
    if has_error {
        let sink = Sink::try_new(&stream_handle)?;
        sink.append(create_error_sound());
        sink.play();
        sink.sleep_until_end();
    }
    
    Ok(())
}