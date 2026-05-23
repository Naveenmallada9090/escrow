use anchor_lang::InstructionData;

#[test]
fn test_make_instruction_exists() {
    // Smoke test that the Anchor-generated instruction types exist and produce data.
    // (Full end-to-end tests with LiteSVM need proper account setup + `anchor build`.)
    let _data = escrow::instruction::Make {
        seed: 42,
        receive: 100,
        deposit: 50,
    }
    .data();
}

#[test]
fn test_take_instruction_exists() {
    let _data = escrow::instruction::Take {}.data();
}

#[test]
fn test_refund_instruction_exists() {
    let _data = escrow::instruction::Refund {}.data();
}
