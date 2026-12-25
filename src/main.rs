mod game;

use game::assets::Assets;
use game::data::MAX_FRAME_DT;
use game::ui::{self, Layout, UiCache};
use game::Game;
use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "Tiny Acres".to_owned(),
        window_width: 1280,
        window_height: 800,
        window_resizable: true,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let assets = Assets::load().await;
    let mut game = Game::load_or_new();
    let mut cache = UiCache::new();

    loop {
        let dt = get_frame_time().min(MAX_FRAME_DT);
        let mut layout = Layout::compute(screen_width(), screen_height(), game.farm.unlocked_plots);
        game.update(dt, &layout);

        // Recompute after the update so a newly bought plot appears immediately.
        layout = Layout::compute(screen_width(), screen_height(), game.farm.unlocked_plots);
        cache.sync(&game);
        ui::draw_frame(&game, &assets, &layout, &cache, game.elapsed);

        next_frame().await;
    }
}
