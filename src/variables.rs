// 2026-02-24 : 변수와 상수에 대해 알아봅시다!
#[allow(dead_code)]
pub fn run() {
    // 1. 본드로 붙인 변수 (불변)
    // C++의 const std::string 이랑 비슷해요.
    let tent_name = "Bell 500"; 
    println!("이번 연휴에 가져온 텐트는 {} 입니다 ⛺", tent_name);

    // 🚨 만약 아래 줄의 주석(//)을 지우고 실행하면? 
    // 컴파일러가 "불변 변수를 왜 바꾸냐!!" 하고 새빨간 에러를 뿜어냅니다.
    // tent_name = "다른 텐트"; 

    // 2. 바퀴 달린 변수 (가변)
    // 값을 바꾸고 싶다면 반드시 'mut'을 붙이세요!
    let mut campfire_wood = 10; 
    println!("처음 장작 개수: {}개 🪵", campfire_wood);

    // 불멍을 위해 장작 3개를 태웠습니다! (값 변경 성공)
    campfire_wood = campfire_wood - 3; 
    println!("불멍 타임~🔥 남은 장작: {}개", campfire_wood);
}