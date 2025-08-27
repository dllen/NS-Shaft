use macroquad::prelude::*;
use ::rand::{thread_rng, Rng};

mod chinese_text;
use chinese_text::get_text;

mod stickman;
use stickman::draw_animated_stickman;

const SCREEN_WIDTH: f32 = 800.0;
const SCREEN_HEIGHT: f32 = 600.0;
const PLAYER_SIZE: f32 = 40.0;
const PLATFORM_WIDTH: f32 = 100.0;
const PLATFORM_HEIGHT: f32 = 10.0;
const GRAVITY: f32 = 500.0;
const JUMP_FORCE: f32 = -300.0;
const MOVE_SPEED: f32 = 200.0;

#[derive(Clone, Copy, PartialEq)]
enum PlatformType {
    Normal,
    Flip,
    Jump,
    Conveyor(f32), // 传送带方向
    Spike,
}

#[derive(Clone)]
struct Platform {
    x: f32,
    y: f32,
    platform_type: PlatformType,
    flipped: bool,
}

struct Player {
    x: f32,
    y: f32,
    velocity_x: f32,
    velocity_y: f32,
    health: i32,
    max_health: i32,
    on_ground: bool,
}

struct Game {
    player: Player,
    platforms: Vec<Platform>,
    camera_y: f32,
    floor_count: i32,
    game_over: bool,
    score: i32,
    time: f32,
}

impl Game {
    fn new() -> Self {
        let mut game = Game {
            player: Player {
                x: SCREEN_WIDTH / 2.0,
                y: 100.0,
                velocity_x: 0.0,
                velocity_y: 0.0,
                health: 3,
                max_health: 3,
                on_ground: false,
            },
            platforms: Vec::new(),
            camera_y: 0.0,
            floor_count: 0,
            game_over: false,
            score: 0,
            time: 0.0,
        };
        
        game.generate_initial_platforms();
        game
    }

    fn generate_initial_platforms(&mut self) {
        let mut rng = thread_rng();
        
        // 生成起始平台
        self.platforms.push(Platform {
            x: SCREEN_WIDTH / 2.0 - PLATFORM_WIDTH / 2.0,
            y: 150.0,
            platform_type: PlatformType::Normal,
            flipped: false,
        });

        // 生成更多平台
        for i in 1..50 {
            let y = 150.0 + i as f32 * 120.0;
            let platform_count = rng.gen_range(2..5);
            
            for _ in 0..platform_count {
                let x = rng.gen_range(50.0..SCREEN_WIDTH - PLATFORM_WIDTH - 50.0);
                let platform_type = if i > 10 && rng.gen_bool(0.3) {
                    PlatformType::Spike
                } else {
                    match rng.gen_range(0..4) {
                        0 => PlatformType::Normal,
                        1 => PlatformType::Flip,
                        2 => PlatformType::Jump,
                        _ => PlatformType::Conveyor(if rng.gen_bool(0.5) { 100.0 } else { -100.0 }),
                    }
                };
                
                self.platforms.push(Platform {
                    x,
                    y,
                    platform_type,
                    flipped: false,
                });
            }
        }
    }

    fn update(&mut self, dt: f32) {
        if self.game_over {
            return;
        }

        // 更新时间用于动画
        self.time += dt;

        // 处理输入
        if is_key_down(KeyCode::Left) {
            self.player.velocity_x = -MOVE_SPEED;
        } else if is_key_down(KeyCode::Right) {
            self.player.velocity_x = MOVE_SPEED;
        } else {
            self.player.velocity_x *= 0.8; // 摩擦力
        }

        // 重力
        self.player.velocity_y += GRAVITY * dt;

        // 更新玩家位置
        self.player.x += self.player.velocity_x * dt;
        self.player.y += self.player.velocity_y * dt;

        // 边界检查
        if self.player.x < 0.0 {
            self.player.x = 0.0;
        } else if self.player.x > SCREEN_WIDTH - PLAYER_SIZE {
            self.player.x = SCREEN_WIDTH - PLAYER_SIZE;
        }

        // 检查平台碰撞
        self.check_platform_collisions();

        // 更新摄像机
        if self.player.y > self.camera_y + 200.0 {
            self.camera_y = self.player.y - 200.0;
            self.floor_count = (self.camera_y / 120.0) as i32;
            self.score = self.floor_count;
        }

        // 检查游戏结束条件
        if self.player.health <= 0 || self.player.y > self.camera_y + SCREEN_HEIGHT + 100.0 {
            self.game_over = true;
        }

        // 生成更多平台
        if self.platforms.len() < 200 {
            self.generate_more_platforms();
        }
    }

    fn check_platform_collisions(&mut self) {
        self.player.on_ground = false;
        
        for platform in &mut self.platforms {
            let player_rect = Rect::new(
                self.player.x,
                self.player.y,
                PLAYER_SIZE,
                PLAYER_SIZE,
            );
            
            let platform_rect = Rect::new(
                platform.x,
                platform.y,
                PLATFORM_WIDTH,
                PLATFORM_HEIGHT,
            );

            if player_rect.overlaps(&platform_rect) {
                match platform.platform_type {
                    PlatformType::Spike => {
                        self.player.health -= 1;
                        self.player.velocity_y = JUMP_FORCE * 0.5; // 弹开
                    }
                    _ => {
                        // 从上方落下
                        if self.player.velocity_y > 0.0 && 
                           self.player.y < platform.y {
                            self.player.y = platform.y - PLAYER_SIZE;
                            self.player.velocity_y = 0.0;
                            self.player.on_ground = true;

                            // 恢复生命值
                            if self.player.health < self.player.max_health {
                                self.player.health += 1;
                            }

                            // 处理不同类型平台
                            match platform.platform_type {
                                PlatformType::Flip => {
                                    platform.flipped = !platform.flipped;
                                }
                                PlatformType::Jump => {
                                    self.player.velocity_y = JUMP_FORCE * 1.5;
                                }
                                PlatformType::Conveyor(speed) => {
                                    self.player.velocity_x += speed * 0.01;
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
        }
    }

    fn generate_more_platforms(&mut self) {
        let mut rng = thread_rng();
        let start_y = self.platforms.last().map(|p| p.y).unwrap_or(0.0) + 120.0;
        
        for i in 0..20 {
            let y = start_y + i as f32 * 120.0;
            let platform_count = rng.gen_range(2..4);
            
            for _ in 0..platform_count {
                let x = rng.gen_range(50.0..SCREEN_WIDTH - PLATFORM_WIDTH - 50.0);
                let floor_level = (y / 120.0) as i32;
                
                let platform_type = if floor_level > 100 {
                    // 100层以下几乎全是钉子板
                    if rng.gen_bool(0.8) {
                        PlatformType::Spike
                    } else {
                        PlatformType::Normal
                    }
                } else {
                    match rng.gen_range(0..5) {
                        0 => PlatformType::Normal,
                        1 => PlatformType::Flip,
                        2 => PlatformType::Jump,
                        3 => PlatformType::Conveyor(if rng.gen_bool(0.5) { 100.0 } else { -100.0 }),
                        _ => PlatformType::Spike,
                    }
                };
                
                self.platforms.push(Platform {
                    x,
                    y,
                    platform_type,
                    flipped: false,
                });
            }
        }
    }

    fn draw(&self) {
        clear_background(BLACK);

        // 绘制背景网格
        for i in 0..((SCREEN_HEIGHT / 50.0) as i32 + 1) {
            let y = (i as f32 * 50.0 - (self.camera_y % 50.0)) as i32 as f32;
            draw_line(0.0, y, SCREEN_WIDTH, y, 1.0, DARKGRAY);
        }

        // 绘制平台
        for platform in &self.platforms {
            let screen_y = platform.y - self.camera_y;
            if screen_y > -50.0 && screen_y < SCREEN_HEIGHT + 50.0 {
                let color = match platform.platform_type {
                    PlatformType::Normal => GREEN,
                    PlatformType::Flip => if platform.flipped { ORANGE } else { YELLOW },
                    PlatformType::Jump => BLUE,
                    PlatformType::Conveyor(_) => PURPLE,
                    PlatformType::Spike => RED,
                };
                
                draw_rectangle(platform.x, screen_y, PLATFORM_WIDTH, PLATFORM_HEIGHT, color);
                
                // 绘制钉子
                if platform.platform_type == PlatformType::Spike {
                    for i in 0..5 {
                        let spike_x = platform.x + (i as f32 + 0.5) * (PLATFORM_WIDTH / 5.0);
                        draw_triangle(
                            Vec2::new(spike_x - 5.0, screen_y),
                            Vec2::new(spike_x + 5.0, screen_y),
                            Vec2::new(spike_x, screen_y - 10.0),
                            Color::new(0.5, 0.0, 0.0, 1.0),
                        );
                    }
                }
            }
        }

        // 绘制火柴人玩家
        let player_screen_y = self.player.y - self.camera_y;
        draw_animated_stickman(
            self.player.x,
            player_screen_y,
            PLAYER_SIZE,
            WHITE,
            self.player.velocity_x,
            self.player.velocity_y,
            self.time,
        );

        // 绘制UI
        draw_text(&format!("{}: {}", get_text("floor"), self.floor_count), 10.0, 30.0, 30.0, WHITE);
        draw_text(&format!("{}: {}", get_text("health"), self.player.health), 10.0, 60.0, 30.0, WHITE);
        draw_text(&format!("{}: {}", get_text("score"), self.score), 10.0, 90.0, 30.0, WHITE);

        // 绘制生命值
        for i in 0..self.player.max_health {
            let color = if i < self.player.health { RED } else { DARKGRAY };
            draw_rectangle(200.0 + i as f32 * 25.0, 10.0, 20.0, 20.0, color);
        }

        if self.game_over {
            draw_rectangle(0.0, 0.0, SCREEN_WIDTH, SCREEN_HEIGHT, Color::new(0.0, 0.0, 0.0, 0.7));
            draw_text(
                get_text("game_over"),
                SCREEN_WIDTH / 2.0 - 100.0,
                SCREEN_HEIGHT / 2.0 - 50.0,
                50.0,
                WHITE,
            );
            draw_text(
                &format!("{}: {}", get_text("final_score"), self.score),
                SCREEN_WIDTH / 2.0 - 120.0,
                SCREEN_HEIGHT / 2.0,
                30.0,
                WHITE,
            );
            draw_text(
                get_text("restart"),
                SCREEN_WIDTH / 2.0 - 120.0,
                SCREEN_HEIGHT / 2.0 + 50.0,
                30.0,
                WHITE,
            );
        }

        // 绘制操作说明
        draw_text(get_text("controls"), 10.0, SCREEN_HEIGHT - 60.0, 20.0, LIGHTGRAY);
        draw_text(get_text("tip1"), 10.0, SCREEN_HEIGHT - 40.0, 20.0, LIGHTGRAY);
        draw_text(get_text("goal"), 10.0, SCREEN_HEIGHT - 20.0, 20.0, LIGHTGRAY);
    }
}

#[macroquad::main("NS-Shaft - Real Man Goes Down 100 Floors")]
async fn main() {
    let mut game = Game::new();

    loop {
        let dt = get_frame_time();

        if game.game_over && is_key_pressed(KeyCode::R) {
            game = Game::new();
        }

        game.update(dt);
        game.draw();

        next_frame().await;
    }
}