#![allow(warnings)]
use anyhow::Result;
use clap::Parser;
use csv;
use indicatif::ProgressBar;
use itertools::Itertools;
use osmio::OSMObjBase;
use osmio::prelude::*;
use std::fs::File;
use std::io::BufWriter;
use std::path::PathBuf;

#[derive(Parser, Debug)]
struct Args {
    #[arg(short, long)]
    input_filename: PathBuf,

    #[arg(short, long)]
    output_filename: PathBuf,
}

fn main() -> Result<()> {
    let args = Args::parse();

    let input_fp = std::fs::File::open(&args.input_filename)?;
    let input_bar = ProgressBar::new(input_fp.metadata()?.len()).with_message("Reading input file");
    let rdr = input_bar.wrap_read(input_fp);
    let mut reader = osmio::stringpbf::PBFReader::new(rdr);

    let mut buf = Vec::with_capacity(10);

    let mut wtr = csv::Writer::from_writer(BufWriter::new(File::create(args.output_filename)?));

    wtr.write_record([
        "osm_type",
        "osm_id",
        "i_version",
        "i_name",
        "i_timestamp",
        "j_version",
        "j_name",
        "j_timestamp",
        "k_version",
        "k_name",
        "k_timestamp",
        "i_j_duration",
        "j_k_duration",
    ])?;

    for (key, chunk) in &reader.objects().chunk_by(|o| (o.object_type(), o.id())) {
        buf.truncate(0);
        buf.extend(chunk);
        if buf.len() < 3 || buf.iter().all(|o| !o.has_tag("name")) {
            continue;
        }

        let mut i = 0;
        let mut j = 0;
        let mut k = 0;
        let N = buf.len();

        // i = version1 & not null
        // j = version2
        // k = version1 again
        // i < j < k

        loop {
            while i < N - 1 && buf[i].tag("name") == buf[i + 1].tag("name") {
                i += 1;
            }
            if i >= N - 2 {
                break;
            }
            while i < N && !buf[i].has_tag("name") {
                i += 1;
            }
            j = i + 1;
            while j < N && buf[i].tag("name") == buf[j].tag("name") {
                j += 1;
            }
            k = j + 1;
            while k < N && buf[i].tag("name") != buf[k].tag("name") {
                k += 1;
            }
            if i >= N || j >= N || k >= N {
                // no match, got to the end.
                break;
            }

            wtr.write_record([
                key.0.name_short(),
                &key.1.to_string(),
                &buf[i].version().unwrap().to_string(),
                buf[i].tag("name").unwrap_or(""),
                &buf[i].timestamp().as_ref().unwrap().to_iso_string(),
                &buf[j].version().unwrap().to_string(),
                buf[j].tag("name").unwrap_or(""),
                &buf[j].timestamp().as_ref().unwrap().to_iso_string(),
                &buf[k].version().unwrap().to_string(),
                buf[k].tag("name").unwrap_or(""),
                &buf[k].timestamp().as_ref().unwrap().to_iso_string(),
                &(buf[j].timestamp().as_ref().unwrap().to_epoch_number()
                    - buf[i].timestamp().as_ref().unwrap().to_epoch_number())
                .to_string(),
                &(buf[k].timestamp().as_ref().unwrap().to_epoch_number()
                    - buf[j].timestamp().as_ref().unwrap().to_epoch_number())
                .to_string(),
            ])?;
            // We have found a possible vandalism
            //dbg!(i, j, k, &names, &names[i], &names[j], &names[k]);
            //println!("Found a change. {}{} v{} {:?} → v{} {:?} → v{} {:?}", key.0.name_short(), key.1, buf[i].version().unwrap(), &names[i], buf[j].version().unwrap(), &names[j], buf[k].version().unwrap(), &names[k]);

            i = k + 1;
            // look further in case this has happened again
        }
    }
    input_bar.finish();

    println!("fin");
    Ok(())
}
