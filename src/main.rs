use ggez::conf::{WindowMode, WindowSetup};
use ggez::event::{self, EventHandler};
use ggez::graphics::{self, Canvas, Color, DrawParam, Image, ImageFormat, LineCap, LineJoin, Quad, Rect, Sampler};
use ggez::input::keyboard::KeyCode;
use ggez::winit::dpi::{LogicalSize, PhysicalSize};
use ggez::winit::monitor::VideoMode;
use ggez::winit::window::{Window, WindowButtons};
use ggez::{Context, ContextBuilder, GameResult};
use rand::prelude::*;

fn main() {
    // Make a Context.
    let (mut ctx, event_loop) = ContextBuilder::new("simple_pong", "Maxim Kozlov")
        .window_setup(WindowSetup::default().title("Simple Pong Game").vsync(true))
        .build()
        .expect("Could not make ggez context!");

    // Create an instance of your event handler.
    // Usually, you should provide it with the Context object to
    // use when setting your game up.

    let my_game = SimplePong::new(&mut ctx);
    ctx.gfx
        .set_resizable(false)
        .expect("Set non-resizable failed");

    ctx.gfx
        .window()
        .set_inner_size(LogicalSize::new(1920.0, 1080.0));

    ctx.gfx
        .set_fullscreen(ggez::conf::FullscreenType::Desktop)
        .expect("Fullscreen failed!");

    ctx.gfx
        .window()
        .set_enabled_buttons(WindowButtons::CLOSE | WindowButtons::MINIMIZE);

    // Run!
    event::run(ctx, event_loop, my_game);
}

struct SimplePong {
    game_image: Image,
    ball_pos: (f32, f32),
    ball_velocity: (f32, f32),
    rng: ThreadRng,
}

impl SimplePong {
    pub fn new(_ctx: &mut Context) -> SimplePong {
        // Load/create resources such as images here.

        let game_render_target =
            Image::new_canvas_image(_ctx, ImageFormat::Rgba8UnormSrgb, 640, 360, 1);

            
        let mut rng = rand::rng();

        SimplePong {
            game_image: game_render_target,
            ball_pos: (320.0, 180.0),
            
            ball_velocity: (((rng.random_range(0..2) as f32) - 0.5) * 240.0, ((rng.random_range(0..2) as f32) - 0.5) * 240.0),
            rng: rng,
        }
    }
}

impl EventHandler for SimplePong {
    fn update(&mut self, _ctx: &mut Context) -> GameResult {
        
        let dt: f32 = _ctx.time.delta().as_secs_f32();

        self.ball_pos.0 += self.ball_velocity.0 * dt;
        self.ball_pos.1 += self.ball_velocity.1 * dt;

        if (self.ball_pos.0 > 640.0) {
            self.ball_pos.0 = 640.0;
            self.ball_velocity.0 = -self.ball_velocity.0;
        }
        if (self.ball_pos.0 < 0.0) {
            self.ball_pos.0 = 0.0;
            self.ball_velocity.0 = -self.ball_velocity.0;
        }

        if (self.ball_pos.1 > 360.0) {
            self.ball_pos.1 = 360.0;
            self.ball_velocity.1 = -self.ball_velocity.1;
        }
        if (self.ball_pos.1 < 0.0) {
            self.ball_pos.1 = 0.0;
            self.ball_velocity.1 = -self.ball_velocity.1;
        }

        Ok(())
    }

    fn key_down_event(
        &mut self,
        ctx: &mut Context,
        input: ggez::input::keyboard::KeyInput,
        _repeated: bool,
    ) -> GameResult {
        match input.keycode {
            Some(virtual_key) => {
                if virtual_key == KeyCode::Escape {
                    ctx.request_quit();
                }
            }
            None => {}
        }

        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas = Canvas::from_image(ctx, self.game_image.clone(), Some(Color::BLACK));

        canvas.set_sampler(Sampler::nearest_clamp());

        canvas.draw(&Quad, DrawParam::new().dest_rect(Rect::new(self.ball_pos.0-3.0, self.ball_pos.1-3.0, 6.0, 6.0)));
        

        canvas.finish(ctx);

        let mut frame = Canvas::from_frame(ctx, Color::BLACK);

        frame.set_sampler(Sampler::nearest_clamp());

        frame.draw(&self.game_image, DrawParam::new().scale([3.0, 3.0]));

        frame.finish(ctx)
    }
}
