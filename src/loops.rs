// 1. 필요한 도구(라이브러리)를 이 파일 안에서 다시 불러옵니다.
use std::{thread, time};

// 2. pub를 붙여야 main에서 부를 수 있습니다!
#[allow(dead_code)]
pub fn run() {
    let mut firewood = 5;

    println!("🔥 모닥불을 피웠습니다. (loops.rs 파일 실행 중)");

    loop {
        if firewood == 0 {
            println!("💨 불이 꺼졌습니다.");
            break;
        }

        println!("   타닥... 타닥... 🔥 (남은 장작: {}개)", firewood);
        thread::sleep(time::Duration::from_millis(1000));
        firewood -= 1;
    }
}