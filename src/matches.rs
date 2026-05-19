#[allow(dead_code)]
pub fn run() {   

    // 1. C++에서는 불가능한 '문자열(String)' 매칭!
    let server_cmd = "START";
    match server_cmd {
        "START" => println!("🟢 서버를 시작합니다."),
        "STOP"  => println!("🔴 서버를 정지합니다."),
        "RESTART" => println!("🔄 서버를 재시작합니다."),
        _ => println!("❓ 알 수 없는 명령어입니다."), // C++의 default 역할
    }

    // 2. C++ 개발자가 환장하는 '범위(Range)' 매칭!
    let ping_latency = 45; // 45ms
    match ping_latency {
        0..=10 => println!("🚀 핑 속도 최고! (0~10ms)"),
        11..=50 => println!("👍 핑 속도 양호! (11~50ms)"),
        51..=100 => println!("🐢 핑 속도 느림... (51~100ms)"),
        _ => println!("🔌 연결 지연 심각!"),
    }

    // 3. 튜플(여러 값 동시에) 매칭!
    let coordinate = (0, 5); // (x, y) 좌표
    match coordinate {
        (0, 0) => println!("원점에 있습니다."),
        (x, 0) => println!("X축 위에 있습니다. x값: {}", x),
        (0, y) => println!("Y축 위에 있습니다. y값: {}", y),
        (x, y) => println!("우주 미아입니다. 좌표: ({}, {})", x, y),
    }
}