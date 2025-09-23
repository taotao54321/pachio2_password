use pachio2_password::*;

#[test]
fn roundtrip() {
    let state = GameState {
        score: Score::new([0x67, 0x75, 0x22]),
        hand_ball_count: HandBallCount::new([0x00, 0x01, 0x00]),
        stage_win_count: 0,
        life: Life::new(5).unwrap(),
        stage: Stage::new(10).unwrap(),
        event_flags: [0xEB, 0xF7, 0xED, 0xFF, 0x07],
        key: 0xCD,
    };
    let password: Password = "ぼやぺぐどぞしむてぱぺとぶずぱぽそひびぷ".parse().unwrap();

    assert_eq!(save_to_password(&state), password);
    assert_eq!(load_from_password(&password).unwrap(), state);
}
