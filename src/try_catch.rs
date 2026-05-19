// 파일명: src/try_catch.rs

#[allow(dead_code)]
pub fn run() {
    let bad_packet = "설렁탕";

    println!("=== C++의 try-catch를 Rust로 번역하기 ===");

    // C++의 try 블록 진입!
    // (위험한 함수를 호출하고, 그 결과를 result 봉투에 받습니다)
    let result: Result<f64, std::num::ParseFloatError> = bad_packet.parse();

    // 여기가 바로 C++의 catch 로직입니다!
    match result {
        // C++: try 블록 안에서 에러 없이 무사히 끝났을 때
        Ok(val) => {
            println!("✅ 파싱 성공! (try 성공): {}", val);
        }
        
        // C++: catch (const ParseFloatError& e) 블록!
        Err(e) => {
            // 프로그램이 죽지 않고 이곳으로 안전하게 들어옵니다.
            println!("🚨 에러를 잡았습니다! (Catch): {}", e);
            println!("   -> 기본값 0.0으로 복구합니다...");
            let _recovered_val = 0.0;
        }
    }
}