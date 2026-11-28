use anchor_lang::Space;
use equbchain::state::{Circle, Invite, Member, Round};

#[test]
fn test_pt21_account_sizes_and_rent() {
    let circle_size = 8 + Circle::INIT_SPACE;
    let member_size = 8 + Member::INIT_SPACE;
    let round_size = 8 + Round::INIT_SPACE;
    let invite_size = 8 + Invite::INIT_SPACE;

    assert_eq!(circle_size, 232, "Circle size must be 232 bytes");
    assert_eq!(member_size, 95, "Member size must be 95 bytes");
    assert_eq!(round_size, 182, "Round size must be 182 bytes");
    assert_eq!(invite_size, 81, "Invite size must be 81 bytes");

    let rent_fn = |size: usize| -> u64 { (128 + size as u64) * 6960 };

    assert_eq!(rent_fn(circle_size), 2_505_600);
    assert_eq!(rent_fn(member_size), 1_552_080);
    assert_eq!(rent_fn(round_size), 2_157_600);
    assert_eq!(rent_fn(invite_size), 1_454_640);
    assert_eq!(rent_fn(165), 2_039_280); // Vault
}
