use pa24r::*;

#[test]
fn assemble_hello() {
    let source = include_str!("../../../sw-vibe-coding/pv24a/hello.spc");
    let result = assemble(source);
    assert!(result.errors.is_empty(), "errors: {:?}", result.errors);
    assert_eq!(result.entry_point, 0, "main should be at offset 0");
    assert_eq!(result.data.len(), 7, "Hello\\n\\0 = 7 bytes");
    assert!(!result.code.is_empty());
}

#[test]
fn assemble_hello_to_p24() {
    let source = include_str!("../../../sw-vibe-coding/pv24a/hello.spc");
    let binary = assemble_to_p24(source).expect("assembly should succeed");
    assert_eq!(&binary[0..4], &P24_MAGIC);
    assert_eq!(binary[4], P24_VERSION);
    assert!(binary.len() > P24_HEADER_SIZE);
}

#[test]
fn round_trip_hello() {
    let source = include_str!("../../../sw-vibe-coding/pv24a/hello.spc");
    let result = assemble(source);
    assert!(result.errors.is_empty());

    let binary = assemble_to_p24(source).unwrap();
    let loaded = load_p24(&binary).unwrap();

    assert_eq!(loaded.entry_point, result.entry_point);
    assert_eq!(loaded.code, result.code);
    assert_eq!(loaded.data, result.data);
    assert_eq!(loaded.global_count, result.global_count);
}

#[test]
fn assemble_arith() {
    let source = include_str!("../../../sw-vibe-coding/pv24a/tests/t02-arith.spc");
    let result = assemble(source);
    assert!(result.errors.is_empty(), "errors: {:?}", result.errors);
}

#[test]
fn assemble_globals() {
    let source = include_str!("../../../sw-vibe-coding/pv24a/tests/t03-globals.spc");
    let result = assemble(source);
    assert!(result.errors.is_empty(), "errors: {:?}", result.errors);
    assert_eq!(result.global_count, 1);
}

#[test]
fn assemble_loop() {
    let source = include_str!("../../../sw-vibe-coding/pv24a/tests/t04-loop.spc");
    let result = assemble(source);
    assert!(result.errors.is_empty(), "errors: {:?}", result.errors);
}

#[test]
fn assemble_stack() {
    let source = include_str!("../../../sw-vibe-coding/pv24a/tests/t05-stack.spc");
    let result = assemble(source);
    assert!(result.errors.is_empty(), "errors: {:?}", result.errors);
}

#[test]
fn assemble_compare() {
    let source = include_str!("../../../sw-vibe-coding/pv24a/tests/t06-compare.spc");
    let result = assemble(source);
    assert!(result.errors.is_empty(), "errors: {:?}", result.errors);
}

#[test]
fn assemble_memory() {
    let source = include_str!("../../../sw-vibe-coding/pv24a/tests/t07-memory.spc");
    let result = assemble(source);
    assert!(result.errors.is_empty(), "errors: {:?}", result.errors);
}

#[test]
fn assemble_nested() {
    let source = include_str!("../../../sw-vibe-coding/pv24a/tests/t08-nested.spc");
    let result = assemble(source);
    assert!(result.errors.is_empty(), "errors: {:?}", result.errors);
}

// t09-bitwise uses shl/xor opcodes not in the current COR24 spec — skipped

#[test]
fn assemble_traps() {
    let source = include_str!("../../../sw-vibe-coding/pv24a/tests/t10-traps.spc");
    let result = assemble(source);
    assert!(result.errors.is_empty(), "errors: {:?}", result.errors);
}

#[test]
fn round_trip_all_tests() {
    let test_files = [
        include_str!("../../../sw-vibe-coding/pv24a/tests/t01-hello.spc"),
        include_str!("../../../sw-vibe-coding/pv24a/tests/t02-arith.spc"),
        include_str!("../../../sw-vibe-coding/pv24a/tests/t03-globals.spc"),
        include_str!("../../../sw-vibe-coding/pv24a/tests/t04-loop.spc"),
        include_str!("../../../sw-vibe-coding/pv24a/tests/t05-stack.spc"),
        include_str!("../../../sw-vibe-coding/pv24a/tests/t06-compare.spc"),
        include_str!("../../../sw-vibe-coding/pv24a/tests/t07-memory.spc"),
        include_str!("../../../sw-vibe-coding/pv24a/tests/t08-nested.spc"),
        // t09-bitwise skipped: uses shl/xor not in current spec
        include_str!("../../../sw-vibe-coding/pv24a/tests/t10-traps.spc"),
    ];

    for (i, source) in test_files.iter().enumerate() {
        let binary = assemble_to_p24(source)
            .unwrap_or_else(|e| panic!("test file {i}: assembly failed: {e:?}"));
        let loaded =
            load_p24(&binary).unwrap_or_else(|e| panic!("test file {i}: load failed: {e}"));
        let result = assemble(source);
        assert_eq!(loaded.code, result.code, "test file {i}: code mismatch");
        assert_eq!(loaded.data, result.data, "test file {i}: data mismatch");
    }
}

#[test]
fn load_p24_errors() {
    // Too short
    assert!(matches!(load_p24(&[]), Err(LoadError::TooShort)));
    assert!(matches!(load_p24(&[0; 10]), Err(LoadError::TooShort)));

    // Bad magic
    let mut bad = vec![0u8; 18];
    assert!(matches!(load_p24(&bad), Err(LoadError::BadMagic)));

    // Bad version
    bad[0..4].copy_from_slice(&P24_MAGIC);
    bad[4] = 99;
    assert!(matches!(load_p24(&bad), Err(LoadError::BadVersion(99))));

    // Truncated
    bad[4] = P24_VERSION;
    bad[8] = 10; // code_size = 10 but body is empty
    assert!(matches!(load_p24(&bad), Err(LoadError::Truncated)));
}

#[test]
fn error_unknown_mnemonic() {
    let source = ".proc main 0\nbogus\nhalt\n.end\n";
    let result = assemble(source);
    assert!(!result.errors.is_empty());
    assert!(result.errors[0].message.contains("unknown mnemonic"));
}

#[test]
fn error_unresolved_symbol() {
    let source = ".proc main 0\ncall nonexistent\nhalt\n.end\n";
    let result = assemble(source);
    assert!(!result.errors.is_empty());
    assert!(result.errors[0].message.contains("unresolved symbol"));
}

#[test]
fn error_missing_main() {
    let source = ".proc foo 0\nhalt\n.end\n";
    let result = assemble(source);
    assert!(
        result
            .errors
            .iter()
            .any(|e| e.message.contains("missing .proc main"))
    );
}

#[test]
fn metadata_directives_skipped() {
    let source = "\
.module test
.export main
.extern _runtime_fn
.proc main 0
    halt
.end
.endmodule
";
    let result = assemble(source);
    assert!(result.errors.is_empty(), "errors: {:?}", result.errors);
    // enter 0 (auto from .proc), halt, leave (auto from .end)
    assert_eq!(result.code, vec![0x40, 0x00, 0x00, 0x41]);
}

#[test]
fn const_symbol_resolution() {
    let source = "\
.const ANSWER 42
.proc main 0
    push ANSWER
    halt
.end
";
    let result = assemble(source);
    assert!(result.errors.is_empty(), "errors: {:?}", result.errors);
    // enter 0 (auto), push 42, halt, leave (auto)
    assert_eq!(result.code, vec![0x40, 0x00, 0x01, 42, 0, 0, 0x00, 0x41]);
}
