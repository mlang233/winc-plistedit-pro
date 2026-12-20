use plist::Value;
use std::{env, fs, io::{self, Read}, path::PathBuf};

fn xml(value: &Value) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut out = Vec::new();
    value.to_writer_xml(&mut out)?;
    Ok(out)
}

fn read_path(path: &PathBuf) -> Result<Value, Box<dyn std::error::Error>> {
    Ok(Value::from_file(path)?)
}

fn convert(path: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    let value = read_path(&path)?;
    let bytes = xml(&value)?;
    let tmp = path.with_extension("plist.winc-tmp");
    fs::write(&tmp, &bytes)?;
    fs::rename(&tmp, &path)?;
    io::Write::write_all(&mut io::stdout(), &bytes)?;
    Ok(())
}

fn validate(path: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    let value = read_path(&path)?;
    let kind = match &value { Value::Dictionary(_) => "dictionary", Value::Array(_) => "array", _ => "scalar" };
    let count = match &value { Value::Dictionary(v) => v.len(), Value::Array(v) => v.len(), _ => 0 };
    if count > 0 { println!("Valid property list ({kind}, {count} entries)"); }
    else { println!("Valid property list ({kind})"); }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("format") => { let mut input = Vec::new(); io::stdin().read_to_end(&mut input)?; let value = Value::from_reader_xml(input.as_slice())?; io::Write::write_all(&mut io::stdout(), &xml(&value)?)?; }
        Some("convert") => convert(PathBuf::from(args.next().ok_or("usage: plist-tool convert FILE")?))?,
        Some("validate") => validate(PathBuf::from(args.next().ok_or("usage: plist-tool validate FILE")?))?,
        _ => { eprintln!("usage: plist-tool <format|convert|validate> [FILE]"); std::process::exit(2); }
    }
    Ok(())
}
