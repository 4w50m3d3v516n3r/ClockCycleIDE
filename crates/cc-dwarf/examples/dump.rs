//! `cargo run -p cc-dwarf --example dump -- program.elf /project/folder`: what the debugger
//! knows about the person's own files.

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let p = cc_dwarf::Program::load(&std::fs::read(&a[1]).expect("the file"), &a[2]).expect("a program");
    println!("{} files, {} scopes, {} types, {} statics", p.files.len(), p.scopes.len(), p.types.len(), p.statics.len());
    for s in &p.statics {
        println!("static {}: {}", s.name, s.kind.map_or("?", |k| &p.kind(k).name));
    }
    for (i, f) in p.files.iter().enumerate().filter(|(i, _)| p.is_ours(*i as u32)) {
        println!("{f}");
        let mut line = 1;
        while let Some(s) = p.bind(i as u32, line) {
            let names: Vec<_> = s.addresses.iter().map(|x| p.place(*x, true).and_then(|f| f.scope).map_or("", |s| &p.scopes[s as usize].name)).collect();
            println!("  {}: {:04X?} {names:?}", s.line, s.addresses);
            line = s.line + 1;
        }
    }
}
