fn main() {
    // Processes every *.lalrpop under src/, mirroring the directory layout into
    // OUT_DIR. The grammar lives at src/parser/grammar.lalrpop and is pulled in
    // via lalrpop_mod!(pub grammar, "/parser/grammar.rs") in lib.rs.
    lalrpop::process_root().unwrap();
}
