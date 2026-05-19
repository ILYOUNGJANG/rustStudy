// 파일명: src/functions.rs

// 케이스 1: 가장 일반적인 리턴 (return 키워드 생략, 세미콜론 생략)
// C++: int add(int a, int b) { return a + b; }
pub fn add(a: i32, b: i32) -> i32 {
    // 🚨 멘토의 경고: 여기에 세미콜론(;)을 붙이면 에러가 납니다!
    a + b 
}

// 케이스 2: C++의 void 함수 (아무것도 리턴하지 않음)
// 실제로는 -> () 가 생략되어 있는 형태입니다.
pub fn do_nothing() {
    println!("이 함수는 리턴값이 없습니다. (내부적으로 ()를 리턴함)");
    // 여기는 출력이 목적이므로 세미콜론으로 문장을 끝냅니다.
}

// 케이스 3: 중간에 탈출할 때 (Early Return)
// 반복문이나 조건문 중간에 끝내고 싶을 때는 C++처럼 return을 명시해야 합니다.
pub fn is_even(num: i32) -> bool {
    if num % 2 == 0 {
        return true; // 중간 탈출 시에는 return과 세미콜론(;) 필수!
    }
    
    false // 함수의 맨 마지막은 여전히 생략 가능!
}

#[allow(dead_code)]
pub fn run() {
    let sum = add(10, 20);
    println!("10 + 20 = {}", sum);
    
    do_nothing();
    
    let check = is_even(42);
    println!("42는 짝수인가? {}", check);
}