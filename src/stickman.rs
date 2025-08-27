use macroquad::prelude::*;



pub fn draw_animated_stickman(x: f32, y: f32, size: f32, color: Color, velocity_x: f32, velocity_y: f32, time: f32) {
    let head_radius = size * 0.15;
    let body_height = size * 0.4;
    let arm_length = size * 0.25;
    let leg_length = size * 0.3;
    
    // 根据移动状态调整动画
    let is_moving = velocity_x.abs() > 10.0;
    let is_falling = velocity_y > 50.0;
    let is_jumping = velocity_y < -50.0;
    
    // 头部
    draw_circle(
        x + size * 0.5,
        y + head_radius,
        head_radius,
        color,
    );
    
    // 身体 - 跳跃时稍微倾斜
    let body_tilt = if is_jumping { velocity_x * 0.001 } else { 0.0 };
    draw_line(
        x + size * 0.5,
        y + head_radius * 2.0,
        x + size * 0.5 + body_tilt,
        y + head_radius * 2.0 + body_height,
        2.0,
        color,
    );
    
    // 手臂动画
    let arm_swing = if is_moving { (time * 8.0).sin() * 0.3 } else { 0.0 };
    let arm_y_offset = if is_falling { -0.2 } else if is_jumping { 0.3 } else { 0.0 };
    
    // 左臂
    draw_line(
        x + size * 0.5,
        y + head_radius * 2.0 + body_height * 0.3,
        x + size * 0.5 - arm_length + arm_swing,
        y + head_radius * 2.0 + body_height * 0.6 + arm_y_offset * size,
        2.0,
        color,
    );
    
    // 右臂
    draw_line(
        x + size * 0.5,
        y + head_radius * 2.0 + body_height * 0.3,
        x + size * 0.5 + arm_length - arm_swing,
        y + head_radius * 2.0 + body_height * 0.6 + arm_y_offset * size,
        2.0,
        color,
    );
    
    // 腿部动画
    let leg_swing = if is_moving { (time * 10.0).sin() * 0.4 } else { 0.0 };
    let leg_spread = if is_falling || is_jumping { 0.3 } else { 0.5 };
    
    // 左腿
    draw_line(
        x + size * 0.5,
        y + head_radius * 2.0 + body_height,
        x + size * 0.5 - leg_length * leg_spread + leg_swing,
        y + head_radius * 2.0 + body_height + leg_length,
        2.0,
        color,
    );
    
    // 右腿
    draw_line(
        x + size * 0.5,
        y + head_radius * 2.0 + body_height,
        x + size * 0.5 + leg_length * leg_spread - leg_swing,
        y + head_radius * 2.0 + body_height + leg_length,
        2.0,
        color,
    );
    
    // 表情 - 根据状态变化
    let eye_color = if is_falling { RED } else { BLACK };
    let eye_size = if is_jumping { 1.5 } else { 1.0 };
    
    // 眼睛
    draw_circle(
        x + size * 0.5 - head_radius * 0.4,
        y + head_radius * 0.8,
        eye_size,
        eye_color,
    );
    draw_circle(
        x + size * 0.5 + head_radius * 0.4,
        y + head_radius * 0.8,
        eye_size,
        eye_color,
    );
    
    // 嘴巴 - 根据状态变化
    if is_falling {
        // 惊讶的嘴
        draw_circle(
            x + size * 0.5,
            y + head_radius * 1.2,
            2.0,
            BLACK,
        );
    } else if is_jumping {
        // 开心的嘴
        draw_line(
            x + size * 0.5 - 3.0,
            y + head_radius * 1.2,
            x + size * 0.5 + 3.0,
            y + head_radius * 1.2,
            1.0,
            BLACK,
        );
    }
}