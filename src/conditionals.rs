// 2026-02-25 : 조건문과 if-else에 대해 알아봅시다!
// fn main() {
//     let is_weekend = true;   // 주말인가요?
//     let has_tent = false;    // 텐트가 있나요?
//     let has_car = true;      // 차가 있나요?

//     // 1. AND (&&) - 둘 다 만족해야 함
//     // C++: if (is_weekend && has_tent)
//     if is_weekend && has_tent {
//         println!("주말이고 텐트도 있으니 캠핑 고고! 🚗");
//     } else {
//         println!("조건이 부족해요. 집에서 쉬세요. 🏠");
//     }

//     // 2. OR (||) - 하나라도 만족하면 됨
//     // 차박(Car)이라도 가능할까?
//     if has_tent || has_car {
//         println!("텐트 없으면 차에서 자면 되지! 출발! 🚙");
//     }

//     // 3. NOT (!) - 반대
//     // 주말이 아니라면?
//     if !is_weekend {
//         println!("일해야지 어딜 가요...");
//     }
// }

// 2026-02-26 : 트렁크에 짐을 싣는 시나리오로 변수와 조건문을 활용해봅시다!
#[allow(dead_code)]
pub fn run() {
    // 1. 트렁크 용량 (변하지 않음 -> let)
    let max_capacity = 100;

    // 2. 현재 짐의 양 (계속 추가됨 -> let mut)
    let mut current_load = 0;

    // 짐 무게들
    let tent_weight = 40;
    let table_weight = 20;
    let heater_weight = 30;

    // 날씨 상황
    let is_winter = true; // 겨울인가요?

    println!("--- 짐 싣기 시작! (현재: {}/---)", current_load);

    // 3. 텐트는 필수! (누적 연산 += C++이랑 똑같음)
    current_load += tent_weight;
    println!("텐트 실음! (현재: {})", current_load);

    // 4. 테이블도 필수!
    current_load += table_weight;
    println!("테이블 실음! (현재: {})", current_load);

    // 5. 난로는 '겨울'이고 '공간이 남을 때'만 챙김 (AND 조건)
    // C++: if (is_winter && (current_load + heater_weight <= max_capacity))
    if is_winter && (current_load + heater_weight <= max_capacity) {
        current_load += heater_weight;
        println!("겨울이라 난로도 챙겼습니다! 🔥");
    } else {
        println!("난로는 뺍니다. (여름이거나 자리가 없어요)");
    }

    println!("--- 최종 점검 ---");

    // 6. 최종 판단 (공간 초과했나?)
    if current_load > max_capacity {
        println!("🚨 짐이 너무 많아요! 트렁크 안 닫힘!");
    } else if current_load == max_capacity {
        println!("와우... 1도 남김없이 꽉 채웠네요. 테트리스 장인! 👍");
    } else {
        // C++ 개발자를 위한 팁: Rust에는 포맷팅할 때 연산도 가능함! (근데 중괄호 밖에서)
        println!("자리가 {}만큼 남았네요. 라면 더 챙기세요! 🍜", max_capacity - current_load);
    }
}