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

////////////////////////////////////
// use std::error::Error;
// // 어떤 종류의 에러든 반환할 수 있는 함수
// fn parse_and_read(text: &str) -> Result<f64, Box<dyn Error>> {
//     // ParseFloatError 발생 가능
//     let num: f64 = text.parse()?; 
    
//     // io::Error 발생 가능
//     let _file = std::fs::read_to_string("config.txt")?; 
//     Ok(num)
// }
// pub fn run() {
//     // 호출하는 곳이 바로 C++의 catch 블록 역할을 합니다!
//     match parse_and_read("123.45") {
//         Ok(val) => println!("성공: {}", val),
//         Err(e) => {
//             // 어떤 에러가 발생했든 여기서 다 잡힙니다.
//             println!("🚨 일반 에러 발생(catch): {}", e);
//         }
//     }
// }

// [실행해보면 컴파일 에러남 -> ? 연산자는 에러를 리턴 함수에서만 쓸 수 있음]
// 에러가 발생할 가능성이 있는 함수는 반환 타입이 반드시 Result여야 합니다.
////////////////////////////////////
//use std::panic;
// pub fn run_panic_catch() {
//     println!("=== Panic(강제 종료) catch 하기 ===");
//     // C++의 try 블록과 유사 (패닉이 발생할 수 있는 람다 함수 실행)
//     let result = panic::catch_unwind(|| {
//         println!("위험한 코드 실행 중...");
//         let v = vec![1, 2, 3];
//         let _val = v[99]; // 🚨 인덱스 오버플로우 Panic 발생!
//     });
//     // C++의 catch (...) 블록
//     match result {
//         Ok(_) => println!("✅ 아무 문제 없이 끝났습니다."),
//         Err(_) => {
//             println!("🚨 프로그램 강제 종료(Panic)를 억제하고 성공적으로 잡았습니다!");
//         }
//     }
// }
