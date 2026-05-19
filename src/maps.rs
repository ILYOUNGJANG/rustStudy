 // src/maps.rs

// 파일 맨 위에 선언해야 이 모듈 안에서 HashMap을 쓸 수 있습니다.
use std::collections::HashMap; 

#[allow(dead_code)]
pub fn run() {

    // 1.map의 생성 및 초기화
    /////////////////////////////////////////////////////////
    let mut sntp_cache: HashMap<String, f64> = HashMap::new();

    println!("=== 📡 SNTP 데이터 수신 중 ===");

    let server_name = String::from("time.google.com");
    let offset = 0.015; 
    
    sntp_cache.insert(server_name, offset);
    
    let target = "time.google.com";
    match sntp_cache.get(target) {
        Some(val) => println!("✅ 찾았습니다! {} 서버의 오차: {}초", target, val),
        None => println!("❌ 앗! {} 서버 정보가 맵에 없어요.", target),
    }
    // 참고
    // 0 => println!("응애"),
    // // 패턴 뒤에 'if 조건문'을 붙일 수 있습니다! (C++ 개발자들이 환호하는 기능)
    // n if n > 0 && n < 18 => println!("미성년자입니다. 나이: {}", n),
    // _ => println!("어른입니다."),

    //1) Option을 활용한 안전한 접근
    // // match 대신 이렇게 쓰면 훨씬 깔끔해요!
    // if let Some(val) = sntp_cache.get("time.google.com") {
    //     // 캡슐 안에 값이 있을 때만 이 블록이 실행됩니다.
    //     println!("✅ 값만 쏙 빼먹기: {}", val);
    // }
    // // 값이 없으면? 에러도 안 나고 그냥 조용히 넘어갑니다. (None 처리 생략 가능)

    //2) Option을 무시한 위험한 접근 (unwrap)
    // // match 없이 상자(Option)를 강제로 부숴서 내용물을 꺼냅니다.
    // let val = sntp_cache.get("time.google.com").unwrap();
    // println!("강제 추출한 값: {}", val);

    // 2. map의 삭제
    /////////////////////////////////////////////////////////
    println!("삭제 전 크기: {}", sntp_cache.len());

    // 2. 데이터 삭제 (C++의 erase)
    // 🚨 주의: 삭제할 키를 찾을 때는 반드시 '&'를 붙여서 참조로 넘깁니다!
    let removed_item = sntp_cache.remove(&"time.google.com".to_string());

    // 3. 삭제 결과 확인 (여기도 어김없이 Option 캡슐이 나옵니다)
    match removed_item {
        Some(val) => println!("🗑️ 삭제 완료! 버려진 오차 값: {}", val),
        None => println!("🤷‍♂️ 엥? 지울 데이터가 애초에 없었는데요?"),
    }

    println!("삭제 후 크기: {}", sntp_cache.len());


    // 3. map의 순회
    /////////////////////////////////////////////////////////
    sntp_cache.insert("time.google.com".to_string(), 0.015);
    sntp_cache.insert("time.windows.com".to_string(), 0.042);
    sntp_cache.insert("time.nist.gov".to_string(), 0.008);

    // 1. 읽기 전용 순회 (가장 많이 씁니다!)
    println!("=== 📡 전체 SNTP 서버 오차 현황 (읽기) ===");
    for (server, offset) in &sntp_cache {
        println!("서버: {}, 오차: {}초", server, offset);
    }

    // 2. 쓰기 가능 순회 (오차 보정하기)
    println!("\n=== 🛠️ 전체 서버 오차 0.01초 일괄 보정 (쓰기) ===");
    for (server, offset) in &mut sntp_cache {
        // 🚨 수사관의 경고: 값(offset)을 바꿀 때는 반드시 역참조(*) 필수!
        // 서버 이름(server)은 바꿀 수 없습니다.
        *offset += 0.01; 
        println!("{} 보정 완료 -> {}초", server, offset);
    }
}