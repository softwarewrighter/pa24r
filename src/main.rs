use std::process;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() < 2 || args.iter().any(|a| a == "-h" || a == "--help") {
        eprintln!("pa24r — P-Code Assembler for COR24");
        eprintln!();
        eprintln!("Usage: pa24r [OPTIONS] <input.spc> -o <output.p24>");
        eprintln!();
        eprintln!("Options:");
        eprintln!("  -o, --output <file>    Output .p24 file (required)");
        eprintln!("  -v, --verbose          Print assembly stats");
        eprintln!("  --dump                 Hex dump of output");
        eprintln!("  -h, --help             Show this help");
        process::exit(if args.len() < 2 { 1 } else { 0 });
    }

    eprintln!("pa24r: assembler not yet implemented");
    process::exit(1);
}
