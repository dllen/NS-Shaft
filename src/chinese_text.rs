// Text localization module

// 预定义的中文文本映射
pub fn get_text(key: &str) -> &'static str {
    match key {
        "floor" => "Floor",
        "health" => "Health", 
        "score" => "Score",
        "game_over" => "GAME OVER!",
        "final_score" => "Final Score",
        "restart" => "Press R to Restart",
        "controls" => "Arrow Keys: Move Left/Right",
        "tip1" => "Avoid spikes, land on platforms to heal",
        "goal" => "Goal: Go down as many floors as possible!",
        _ => "Unknown",
    }
}