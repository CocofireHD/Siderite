//! `/tps` reports the trend lines to its source only; `/tpsbar` toggles the
//! player's own boss bar on and off again.
use horizon_client::{boss_overlay, motion::PlayerMotion};
use horizon_core::geometry::Vec3;
use std::time::Duration;

#[test]
#[ignore = "daily"]
fn tps_reports_and_tpsbar_toggles_the_local_players_bar() {
    crate::game::native_entity_refs::tests::with_game(|game| {
        game.player = Some(PlayerMotion::new(game.motion, Vec3::new(0.5, 64.0, 0.5)).unwrap());
        game.load_bossbars();
        // 120 recorded ticks of 10 ms: the MSPT lines read them back.
        for _ in 0..120 {
            game.clock.record(Duration::from_millis(10));
        }
        game.chat_capture = Some(Vec::new());
        assert_eq!(game.cmd_tps().unwrap(), 1);
        let lines = game.chat_capture.take().unwrap();
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert_eq!(
            lines[0].translation_key(),
            Some("horizon.command.tps.tps")
        );
        assert_eq!(
            lines[1].translation_key(),
            Some("horizon.command.tps.mspt")
        );
        let mspt = lines[1].component();
        assert_eq!(mspt["with"][0]["text"], "10.00 ms", "{mspt}");

        // The bar toggles on: publishing (inside the command) shows it with
        // 10 ms of the 50 ms budget used, so four fifths full, green.
        assert!(game.run_command("tpsbar"));
        let bars = game.boss_overlay.bars(boss_overlay::now_millis());
        assert_eq!(bars.len(), 1, "{bars:?}");
        // The title reads as text, never as the raw key (a client without
        // Horizon's strings gets the fallback template).
        assert!(
            bars[0].name.plain().starts_with("TPS:"),
            "{}",
            bars[0].name.plain()
        );
        assert!((bars[0].progress - 0.8).abs() < 0.01, "{bars:?}");
        assert_eq!(bars[0].color, 3, "green: {bars:?}");

        // And off again.
        assert!(game.run_command("tpsbar"));
        assert!(
            game.boss_overlay.bars(boss_overlay::now_millis()).is_empty(),
            "the bar is taken down"
        );
    });
}
