fn main() {
    if std::env::var("PROFILE").unwrap() == "release" {
        for flag in [
            "/ENTRY:start",
            "/NODEFAULTLIB",
            "/OPT:REF,ICF",
            "/MERGE:.rdata=.text",
        ] {
            println!("cargo:rustc-link-arg={flag}");
        }
    }
}
