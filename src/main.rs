// main.rs 맨 위에 이렇게 선언해야 합니다.
// (확장자 .rs는 뺍니다)
mod variables;
mod conditionals;
mod loops;
mod collections;
mod maps;
mod structs;
mod errors;
mod functions;
mod try_catch;
mod matches;
mod enums;
mod traits;
mod closures;
mod pointer;
mod shared_pointers;
mod async_tasks;
mod async_sequential;
mod async_join_flow;

fn main() {

    //println!("=== 1장: 변수 ===");
    //variables::run(); 

    //println!("\n=== 2장: 조건문 ===");
    //conditionals::run();

    // 3. 반복문(불멍) 실행
    // println!("=== 3장: 반복문(Loop) ===");
    // loops::run();

    // 4. 컬렉션(장비) 실행
    // println!("=== 4장: 컬렉션(장비) ===");
    // collections::run();

    // 5. 해시맵(HashMap) 실행
    // println!("\n=== 5장: 맵(Map)과 Option ===");
    // maps::run();

    // 6. SNTP 데이터 업데이트 실행
    // println!("=== 6장: 구조체(Struct)와 메서드(Impl) ===");
    // structs::run();

    // 7. 에러 처리 실행
    // println!("=== 7장: Result와 에러 처리(?) ===");
    // errors::run();

    // 8. 일반 함수 리턴 처리
    // println!("=== 8장: 일반 함수의 리턴값 처리 ===");
    // functions::run();

    // 9. try-catch의 Rust 버전
    // println!("=== 9장: try-catch는 match가 대신한다! ===");
    // try_catch::run();

    // 10. match는 만능 스위치(Switch)다!
    // println!("=== 10장: match는 만능 스위치(Switch)다! ===");
    // matches::run();

    // 11. Enum 실행
    // println!("=== 11장: 데이터를 품는 열거형(Enum) ===");
    // enums::run();

    // 12. Trait 실행
    // println!("=== 12장: 트레이트(Trait)와 다형성 ===");
    // traits::run();

    // 13. 클로저와 이터레이터 파이프라인 실행
    // println!("=== 13장: 클로저와 이터레이터 파이프라인 ===");
    // closures::run();

    //14. 스마트 포인터 Box<T> 실행
    // println!("=== 14장: 스마트 포인터 Box<T> ===");
    // pointer::run();

    //15. Arc와 Mutex 실행
    // println!("=== 15장: Arc와 Mutex (멀티스레드 데이터 공유) ===");
    // shared_pointers::run();

    // println!("=== 16장: 비동기(Async)와 Tokio ===\n");
    // async_tasks::run();

    // println!("=== 16-2장: 비동기 순차 실행 (의존성 있는 작업) ===\n");
    // async_sequential::run();

    println!("=== 17장: 복수 비동기 작업 후 후속 처리 ===\n");
    async_join_flow::run();
}