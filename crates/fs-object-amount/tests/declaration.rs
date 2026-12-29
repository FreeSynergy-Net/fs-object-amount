//! The golden declaration row of the kind: a change of the marking, the sight or the AI ceiling turns this red and forces the
//! `VERSION` step of the kind in the same head.

use fs_core_objects::{AiCeiling, Declaration, Declared, Marking, Object, Sight, declaration_of};
use fs_object_amount::AmountKind;

fn id() -> fs_core_objects::ObjectId {
    fs_core_objects::ObjectId::from_bytes([1, 2, 3, 4, 5, 6, 0x70, 8, 0x80, 1, 2, 3, 4, 5, 6, 7])
        .expect("a version 7 id")
}

#[test]
fn the_golden_declaration_row_of_the_amount_kind() {
    assert_eq!(
        declaration_of::<AmountKind>(),
        Declaration::new(Marking::Open, Sight::Owner, AiCeiling::Read)
    );
    assert_eq!(AmountKind::VERSION, 1);
    assert_eq!(AmountKind::NAME, "amount");
}

#[test]
fn the_kind_makes_an_object_from_a_good_text_and_refuses_a_bad_one() {
    assert!(Object::<AmountKind>::make(id(), "250.5").is_ok());
    assert!(Object::<AmountKind>::make(id(), "1e3").is_err());
    assert!(Object::<AmountKind>::make(id(), "").is_err());
}
