// 파일명: src/errors.rs

// 1. 숫자로 변환하는 함수 (실패할 수 있으니 Result 봉투를 반환합니다)
// (ParseFloatError는 문자열을 f64로 못 바꿀 때 나는 에러 타입입니다)
pub fn parse_offset(packet: &str) -> Result<f64, std::num::ParseFloatError> {
    
    // 🚨 마법의 물음표(?) 등장!
    // C++: try { val = std::stod(packet); } catch (...) { return error; }
    // Rust: .parse()? 한 방으로 끝! 에러 나면 여기서 바로 함수가 튕겨 나갑니다.
    let val: f64 = packet.parse()?; 
    
    // 무사히 통과했다면 Ok 봉투에 담아서 줍니다.
    Ok(val)
}

#[allow(dead_code)]
// 2. 실행 테스트용 함수
pub fn run() {
    let good_packet = "0.015"; // 정상적인 숫자
    let bad_packet = "설렁탕";   // 숫자로 바꿀 수 없는 쓰레기값

    println!("--- 1. 정상적인 패킷 파싱 ---");
    match parse_offset(good_packet) {
        Ok(val) => println!("✅ 성공! 오차 값: {}", val),
        Err(e) => println!("❌ 에러 발생: {}", e),
    }

    println!("\n--- 2. 쓰레기 패킷 파싱 ---");
    match parse_offset(bad_packet) {
        Ok(val) => println!("✅ 성공! 오차 값: {}", val),
        // 프로그램이 뻗지 않고(Crash), 우아하게 에러 원인을 출력합니다!
        Err(e) => println!("❌ 에러 발생 (프로그램 안 죽음!): {}", e), 
    }
}