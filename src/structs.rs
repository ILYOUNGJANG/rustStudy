// 파일명: src/sntp_update.rs

// 1. 구조체 정의 (데이터)
pub struct NtpData {
    pub server_name: String,
    pub offset: f64,
}

// 2. 메서드 구현 (조종기)
impl NtpData {
    // 생성자
    pub fn new(name: &str, offset: f64) -> Self {
        NtpData {
            server_name: name.to_string(),
            offset: offset,
        }
    }

    // 🚨 CSI 수사관의 핵심 포인트: 데이터를 변경하려면 '&mut self' 필수!
    // C++의 멤버 변수 수정 함수와 같습니다.
    pub fn update_offset(&mut self, new_offset: f64) {
        self.offset = new_offset;
        println!("🔄 [{}] 서버의 오차가 {}초로 업데이트되었습니다.", self.server_name, self.offset);
    }
}

// 🚨 여기에 파괴자(Destructor)를 추가합니다!
// C++의 ~NtpData() 와 완벽히 동일한 역할입니다.
impl Drop for NtpData {
    fn drop(&mut self) {
        // 객체가 죽을 때(메모리에서 사라질 때) 이 코드가 자동 실행됩니다.
        println!("💥 [파괴자 실행] {} 서버와의 연결을 종료하고 메모리를 반환합니다.", self.server_name);
    }
}

#[allow(dead_code)]
// 3. 실행 테스트용 함수
pub fn run() {
    // 변경할 거니까 'mut'으로 선언!
    // let mut my_server = NtpData::new("time.google.com", 0.015);

    // println!("🔄 [{}] 서버의 값이 {}초로 설정되었습니다.", my_server.server_name, my_server.offset);
    
    // // 오차 보정 함수 호출
    // my_server.update_offset(0.002); 

    println!("=== 1. 메인 서버 연결 ===");
    let mut main_server = NtpData::new("time.google.com", 0.015);
    println!("🔄 [{}] 서버의 값이 {}초로 설정되었습니다.", main_server.server_name, main_server.offset);

    main_server.update_offset(0.002); 

    // C++ 개발자들이 사랑하는 '인위적인 스코프(Scope) 만들기' 테스트!
    {
        println!("\n=== 2. 임시 블록 진입 ===");
        let temp_server = NtpData::new("time.apple.com", 0.0);
        println!("임시 서버 생성됨: {}", temp_server.server_name);
        
        println!("=== 3. 임시 블록 끝 (이 직후에 애플 서버 파괴자가 불려야 함!) ===");
    } // 👈 여기서 temp_server의 수명이 끝납니다! (drop 자동 호출)

    println!("\n=== 4. 메인 함수 종료 직전 ===");
}