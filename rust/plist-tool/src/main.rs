use plist::Value;
use std::{
    env, fs,
    io::{self, Read},
    path::{Path, PathBuf},
};

fn xml(value: &Value) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut out = Vec::new();
    value.to_writer_xml(&mut out)?;
    Ok(out)
}

fn read_path(path: &PathBuf) -> Result<Value, Box<dyn std::error::Error>> {
    Ok(Value::from_file(path)?)
}

const EDIT_DIR: &str = ".winc-plistedit";

fn editable_path(path: &Path) -> PathBuf {
    path.parent()
        .unwrap_or_else(|| Path::new("."))
        .join(EDIT_DIR)
        .join(path.file_name().unwrap_or_default())
}

fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    let tmp = path.with_extension("plist.winc-tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

fn ensure_editable_copy(editable: &Path, bytes: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(parent) = editable.parent() {
        fs::create_dir_all(parent)?;
    }
    atomic_write(editable, bytes)?;
    Ok(())
}

fn convert(path: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    let value = read_path(&path)?;
    let bytes = xml(&value)?;
    let editable = editable_path(&path);
    ensure_editable_copy(&editable, &bytes)?;
    println!(
        "Created editable XML view for {}: {}",
        path.display(),
        editable.display()
    );
    Ok(())
}

fn sync(path: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    let parent = path
        .parent()
        .ok_or("editable plist has no parent directory")?;
    if parent.file_name().and_then(|name| name.to_str()) != Some(EDIT_DIR) {
        return Ok(());
    }
    let original = parent
        .parent()
        .ok_or("editable plist has no original directory")?
        .join(path.file_name().ok_or("editable plist has no file name")?);

    // Parse first so an incomplete or invalid edit can never replace the original.
    let value = read_path(&path)?;
    let bytes = xml(&value)?;
    atomic_write(&original, &bytes)?;
    println!("Synced {} back to {}", path.display(), original.display());
    Ok(())
}

fn validate(path: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    let value = read_path(&path)?;
    let kind = match &value {
        Value::Dictionary(_) => "dictionary",
        Value::Array(_) => "array",
        _ => "scalar",
    };
    let count = match &value {
        Value::Dictionary(v) => v.len(),
        Value::Array(v) => v.len(),
        _ => 0,
    };
    if count > 0 {
        println!("Valid property list ({kind}, {count} entries)");
    } else {
        println!("Valid property list ({kind})");
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("format") => {
            let mut input = Vec::new();
            io::stdin().read_to_end(&mut input)?;
            let value = Value::from_reader_xml(input.as_slice())?;
            io::Write::write_all(&mut io::stdout(), &xml(&value)?)?;
        }
        Some("convert") => convert(PathBuf::from(
            args.next().ok_or("usage: plist-tool convert FILE")?,
        ))?,
        Some("sync") => sync(PathBuf::from(
            args.next().ok_or("usage: plist-tool sync EDITABLE_FILE")?,
        ))?,
        Some("validate") => validate(PathBuf::from(
            args.next().ok_or("usage: plist-tool validate FILE")?,
        ))?,
        _ => {
            eprintln!("usage: plist-tool <format|convert|sync|validate> [FILE]");
            std::process::exit(2);
        }
    }
    Ok(())
}
