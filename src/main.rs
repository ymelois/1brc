#![allow(unsafe_code, reason = "needed for SIMD operations")]
#![deny(
    clippy::cargo,
    clippy::complexity,
    clippy::pedantic,
    clippy::perf,
    clippy::style,
    clippy::suspicious,

    // use alloc and core instead of std
    clippy::alloc_instead_of_core,
    clippy::std_instead_of_alloc,
    clippy::std_instead_of_core,

    // always use expect instead of unwrap
    clippy::unwrap_used,

    // deny floating point arithmetic
    clippy::float_arithmetic,

    clippy::allow_attributes_without_reason,
    clippy::missing_assert_message,
    clippy::rc_buffer,
    clippy::rc_mutex,
    clippy::self_named_module_files,
    clippy::semicolon_outside_block,
    clippy::single_char_lifetime_names,
    clippy::str_to_string,
    clippy::string_lit_chars_any,
    clippy::string_to_string,
    clippy::unnecessary_self_imports,
    clippy::unneeded_field_pattern,
    clippy::unseparated_literal_suffix,
    clippy::unused_result_ok,
)]

extern crate alloc;

mod chunks;
mod hash;
mod iter_city;
mod num;
mod record;
mod util;

use std::path::PathBuf;

use crate::chunks::Chunks;
use crate::iter_city::IterCityTemperatures as _;
use crate::record::Records;

#[cfg(not(feature = "thread"))]
fn get_records<P>(path: P) -> Records
where
    P: Into<PathBuf>,
{
    let chunks = Chunks::new(path.into());
    let mut records = Records::new();

    let mut i = 0;
    while let Ok(chunk) = chunks.get_chunk(i, 1_000_000) {
        for (city, temp) in chunk.iter_city_temperatures() {
            records.add(city, temp);
        }
        i += 1;
    }

    records
}

#[cfg(feature = "thread")]
fn get_records<P>(path: P) -> Records
where
    P: Into<PathBuf> + 'static,
{
    use alloc::sync::Arc;

    let thread_count: usize = std::thread::available_parallelism()
        .map(core::num::NonZero::get)
        .unwrap_or(1);
    let (tx, rx) = std::sync::mpsc::channel::<Records>();

    let mut threads = Vec::with_capacity(thread_count);

    let path: Arc<PathBuf> = Arc::new(path.into());

    for thread_index in 0..thread_count {
        let tx = tx.clone();
        let path = path.clone();

        threads.push(std::thread::spawn(move || {
            let chunks = Chunks::new(path.as_path());
            let mut records = Records::new();

            let mut i = 0;
            while let Ok(chunk) = chunks.get_chunk(thread_index + i * thread_count, 1_000_000) {
                for (city, temp) in chunk.iter_city_temperatures() {
                    records.add(city, temp);
                }
                i += 1;
            }

            tx.send(records).expect("Failed to send records");
        }));
    }

    for thread in threads {
        thread.join().expect("Failed to join thread");
    }

    let mut records = Records::new();
    while let Ok(records_thread) = rx.try_recv() {
        records.merge(records_thread);
    }

    records
}

fn main() {
    let sample_file_path = std::env::args().nth(1).expect("No file path provided");

    let records = get_records(sample_file_path);

    for record in records {
        println!("{record}");
    }
}
