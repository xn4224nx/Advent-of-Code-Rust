#[allow(dead_code)]
#[allow(unused_variables)]
#[path = "../src/main.rs"]
mod main;
use main::DataStream;

#[test]
fn new_data_stream_exp0() {
    assert_eq!(
        DataStream::new("./data/example_0.txt", 5),
        DataStream {
            number_series: vec![
                35, 20, 15, 25, 47, 40, 62, 55, 65, 95, 102, 117, 150, 182, 127, 219, 299, 277,
                309, 576,
            ],
            preamble_size: 5
        }
    );
}

#[test]
fn first_invalid_number_exp0() {
    assert_eq!(
        DataStream::new("./data/example_0.txt", 5).first_invalid_number(),
        Some(127)
    );
}

#[test]
fn encryption_weakness_exp0() {
    assert_eq!(
        DataStream::new("./data/example_0.txt", 5).encryption_weakness(),
        Some(62)
    );
}
