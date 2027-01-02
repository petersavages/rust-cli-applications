pub fn parse_args() -> Vec<String> {
    std::env::args().skip(1).collect()
}
