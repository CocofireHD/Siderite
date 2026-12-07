//! Prints the movement coefficients a prepared `movement-properties.nbt` holds for the named blocks:
//! `cargo run -p horizon-world --example movement_dump -- FILE minecraft:bed minecraft:slime_block`
use horizon_core::nbt::{self, Tag};

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("movement-properties.nbt path");
    let names: Vec<String> = args.collect();
    let bytes = std::fs::read(&path).expect("read");
    let (named, _) = nbt::read_named(&bytes, nbt::Limits::default()).expect("parse nbt");
    let Tag::Compound(root) = &named.tag else {
        panic!("not a compound");
    };
    let key = |s: &str| horizon_core::nbt::JavaString::from(s);
    let Some(Tag::Compound(blocks)) = root.get(&key("blocks")) else {
        panic!("no blocks compound");
    };
    for name in &names {
        match blocks.get(&key(name)) {
            Some(Tag::Compound(p)) => {
                let mut out = String::new();
                for (k, v) in p.iter() {
                    let shown = match v {
                        Tag::Float(bits) => format!("{}", f32::from_bits(*bits)),
                        Tag::Byte(b) => format!("{b}"),
                        other => format!("{other:?}"),
                    };
                    out.push_str(&format!("{}={shown} ", k.to_string_lossy()));
                }
                println!("{name}: {out}");
            }
            other => println!("{name}: {other:?}"),
        }
    }
}
