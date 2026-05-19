// 파일명: src/closures.rs
#[allow(dead_code)]
pub fn run() {
    println!("=== 13장: 클로저와 이터레이터 파이프라인 ===");

    // 1. C++ 람다 vs Rust 클로저 비교
    // C++: auto add_ten = [](int x) { return x + 10; };
    let add_ten = |x| x + 10;
    println!("클로저 단독 사용: 5 + 10 = {}", add_ten(5));

    // 2. 본격적인 데이터 가공 공장 가동!
    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    
    // 목표: 짝수만 골라서 -> 10을 곱한 뒤 -> 새로운 벡터(배열)로 만들기
    // 새 상자의 이름표(타입)를 명시해 줘야 collect()가 어떤 상자에 담을지 압니다.
    let result: Vec<i32> = numbers
        .into_iter()             // 1단계: 벨트 위에 하나씩 올린다!
        .filter(|x| x % 2 == 0)  // 2단계: 짝수만 통과시킨다! (홀수는 버림)
        .map(|x| x * 10)         // 3단계: 통과한 녀석들에게 10을 곱한다!
        .collect();              // 4단계: 새로운 Vec 상자에 싹 다 모아 담는다!

    println!("가공 완료된 데이터: {:?}", result);
}