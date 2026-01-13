use std::path::PathBuf;
use rustradio::Complex;
use rustradio::blocks::{DebugSink, FileSource, SoapySdrSource};
use rustradio::graph::{Graph, GraphRunner};
use rustradio::stream::ReadStream;
use soapysdr::Device;
use clap::{Parser, Subcommand};
use log::{info, warn, error, debug};

#[derive(Parser)]
struct Args {
    #[command(subcommand)]
    mode: Mode,
}

#[derive(Subcommand)]
enum Mode {
    Device {
        // SDR Device to Interface with
        #[arg(short, long, help("SDR Device to Interface with"))]
        device: String,

        // Antenna gain [default: 30.0db]
        #[arg(short, long, default_value_t = 30.0, help("Antenna Gain"))]
        gain: f64,
        
        // Target Frequency
        #[arg(short, long, help("Target Frequency"))]
        freq: f64,

        // Channel 
        #[arg(short, long, help("Target Channel"))]
        channel: usize,

        // Sample Rate
        #[arg(short, long, help("Data Sampling Rate"))]
        srate: f64,
    },

    File {
        // Filepath for audio samples instead of live device (Mutually Exclusive with --device)
        #[arg(long, help("Filepath for audio samples instead of Live Device. If set, all other args will be ignored."))]
        file: String,
    }
}

enum Source {
    SoapySdrSource(SoapySdrSource),
    FileSource(FileSource<Complex>),
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Capture CLI args
    let args = Args::parse();

    let dev: Device;
    let (src, prev): (Source, ReadStream<Complex>);

    match args.mode {
        Mode::Device { 
            device, 
            gain, 
            freq, 
            channel, 
            srate
        } => {
            info!("Running in SDR stream mode, ignoring file parameters");
            // Create new device
            dev = Device::new(device.as_str())?;

            // Create and Build SoapySDR Source Block
            let (a, b) = SoapySdrSource::builder(&dev, freq, srate) 
                .channel(channel) 
                .igain(gain) 
                .build()?;

            src = Source::SoapySdrSource(a);
            prev = b;
            debug!("Initialized SoapySdrSource block with device parameters Device: {}, Frequency: {}, Sample Rate: {}, Channel: {}, Gain: {}", device, freq, srate, channel, gain);
        }

        Mode::File { file } => {
            info!("Running in file mode");
            let (a, b) = FileSource::new(PathBuf::from(&file))?;

            // Build File Source Block
            src = Source::FileSource(a);
            prev = b;
            debug!("Initialized FileSource block with file parameter: {}", file);
        }
    }

    // TODO: Create a transform pipeline. Connect blocks using streams.
    // TODO: Build AX.25 Decoder

    // Create Debug Sink Block (For debugging stream errors)
    let debug_sink = DebugSink::new(prev);

    // Create Graph
    let mut graph = Graph::new();

    // Add blocks to graph depending on Source
    match src {
        Source::FileSource(s1) => graph.add(Box::new(s1)),
        Source::SoapySdrSource(s2) => graph.add(Box::new(s2)),
    }

    graph.add(Box::new(debug_sink));

    // start graph
    info!("Graph run initiated");
    graph.run()?;

    Ok(())
}
