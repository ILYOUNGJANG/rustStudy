// 파일명: src/enums.rs

// 1. 상태와 데이터를 동시에 품는 마법의 Enum!
pub enum ServerState {
    Disconnected,                              // C++ 처럼 그냥 상태만 (깡통 로봇)
    Connected(String, f64),                    // 서버 IP(String)와 오차값(f64)을 품음! (자동차 모드)
    Failed { code: u32, reason: String },      // 아예 구조체처럼 이름표를 붙여서 품음! (비행기 모드)
}

#[allow(dead_code)]
pub fn run() {

    // 2. 여러 가지 상태의 서버들 생성
    let server1: ServerState = ServerState::Disconnected;
    let server2 = ServerState::Connected("time.google.com".to_string(), 0.015);
    let server3 = ServerState::Failed { 
        code: 404, 
        reason: "서버 응답 없음".to_string() 
    };
    
    // print_server_state(&server2);  
    // print_server_state(&server3);      
    // print_server_state(&server1);

    // 🌟 C++ 개발자의 심장이 웅장해지는 순간:
    // "모양이 완전히 다른 데이터들을 하나의 벡터 배열에 다 넣을 수 있습니다!"
    let server_list = vec![server1, server2, server3];

    println!("\n=== 🔄 자동화된 서버 상태 점검 시작 ===");
    
    // 어제 배운 for문 순회! (서버 리스트를 빌려옵니다)
    for server in &server_list {
        print_server_state(server);
    }
}

// 수정 완료: (변수명: &타입) 순서로 맞췄습니다!
pub fn print_server_state(current_state: &ServerState) {
    match current_state {
        ServerState::Disconnected => {
            println!("🔌 서버와 연결이 끊어졌습니다.");
        }
        ServerState::Connected(ip, offset) => {
            println!("🟢 연결됨! IP: {}, 오차: {}초", ip, offset);
        }
        ServerState::Failed { code, reason } => {
            println!("🚨 에러 발생! [코드 {}] {}", code, reason);
        }
    }
}