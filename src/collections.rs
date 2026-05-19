#[allow(dead_code)]
pub fn run() {
    ////////////////////////////////////////////////////////////////////////
    // // 1. 배열 (Array) - 고정된 짐 목록
    // // 타입: [&str; 3] -> (문자열 3개짜리, 크기 변경 불가!)
    // let fixed_items = ["텐트", "침낭", "버너"]; 
    
    // println!("--- 필수 장비 (Array) ---");
    // println!("첫 번째 짐: {}", fixed_items[0]);
    // // println!("짐 추가: {}", fixed_items.push("난로")); // ❌ 에러! 배열은 못 늘림.

    // // 2. 벡터 (Vector) - 장보기 바구니
    // // 타입: Vec<&str> -> (힙에 저장, 크기 변경 가능!)
    // // 'vec!' 매크로를 쓰면 초기화를 쉽게 해줍니다.
    // let mut shopping_cart = vec!["라면", "삼겹살"];

    // println!("\n--- 장보기 목록 (Vector) ---");
    
    // // 데이터 추가 (C++의 push_back과 동일)
    // shopping_cart.push("소주"); 
    // shopping_cart.push("쌈장");

    // // 돋보기({:?})로 내용물 한 번에 보기!
    // println!("현재 카트: {:?}", shopping_cart);
    // println!("총 개수: {}개", shopping_cart.len()); // size() 대신 len()

    // // 3. 🚨 CSI 수사관의 함정 (인덱스 오버플로우)
    // // C++: 운 좋으면 이상한 값 나옴, 운 나쁘면 펑! (Undefined Behavior)
    // // Rust: 짤없음. 무조건 강제 종료 (Panic)
    
    // // 주석을 풀고 실행해보세요! 👇
    // // let risk = fixed_items[100];
    ////////////////////////////////////////////////////////////////////////

    // 1. 읽기 전용 (Immutable Borrow)
    // 텐트는 구경만 하고 다시 가져가야 함 -> &
    let tools = vec!["망치", "팩", "도끼"];
    
    println!("--- 1. 장비 점검 (읽기) ---");
    for tool in &tools { // .iter()와 같음
        println!("장비 확인: {}", tool);
    }
    // (여기서 tools는 살아있음!)

    // 2. 쓰기 가능 (Mutable Borrow)
    // 점수를 수정해야 함 -> &mut
    let mut scores = vec![100, 90, 80];
    
    println!("\n--- 2. 점수 수정 (쓰기) ---");
    for score in &mut scores { // .iter_mut()와 같음
        // 🚨 중요: C++과 다르게 역참조(*) 필수!
        *score += 5; 
        println!("보너스 점수 추가! 현재: {}", score);
    }
    // (여기서 scores는 105, 95, 85로 바뀐 채 살아있음!)

    // 3. 소유권 가져오기 (Move / Consume)
    // 땔감은 태우면 사라짐 -> 소유권 이동
    let firewood = vec!["참나무", "소나무"];
    
    println!("\n--- 3. 땔감 태우기 (소비) ---");
    for wood in firewood { // .into_iter()와 같음 (& 없음!)
        println!("{}를 태웁니다... 활활! 🔥", wood);
    }

    // 🚨 여기서 firewood를 다시 쓰려고 하면 에러! (C++ use-after-move)
    // println!("남은 땔감: {:?}", firewood); // <-- 주석 풀면 에러!
    
    for i in 0..10 {
        println!("{}", i);
    }
    for i in 0..=10 { // 👈 .. 뒤에 = 이 붙습니다!
        println!("{}", i);
    }
    for i in (0..10).step_by(2) { // 👈 Iterator의 기능을 활용합니다.
        println!("{}", i);
    }
    for i in (0..10).rev() { // 👈 Range를 뒤집어버립니다(Reverse)!
        println!("{}", i);
    }

    // 서버 이름이 담긴 벡터 생성 (String 타입)
    let servers = vec!["Google", "Apple", "Microsoft"];

    println!("=== 벡터 요소 접근하기 ===");

    // 🔴 방법 1: C++ 스타일 (인덱스 직접 접근)
    // 🚨 주의: 소유권을 뺏지 않기 위해 반드시 참조(&)로 읽어옵니다!
    let second_server = &servers[1]; 
    println!("방법 1 (인덱스): 2번째 서버는 '{}' 입니다.", second_server);

    // 🟢 방법 2: Rust 스타일 (안전한 get 메서드)
    // C++의 .at()과 달리, 프로그램이 죽지 않고 Option 봉투를 줍니다.
    match servers.get(1) {
        Some(name) => println!("방법 2 (get): 안전하게 찾은 2번째 서버는 '{}' 입니다.", name),
        None => println!("에러! 해당 위치에 서버가 없습니다."),
    }

    // 💥 [실험] 주석을 풀면 어떻게 될까요?
    // C++ 였다면 쓰레기값이 나왔겠지만, Rust는 "index out of bounds" 라며 안전하게 프로그램을 강제 종료(Panic) 시킵니다!
    // let missing_server = &servers[10];
}

// iter() - 읽기 전용 (&T): C++ const auto&
// "그냥 구경만 할게." (원본 유지)

// iter_mut() - 쓰기 가능 (&mut T): C++ auto&
// "내용을 고칠 거야." (원본 유지 + 변경)

// into_iter() - 소비 (T): C++ std::move
// "내가 다 가져가서 써버릴 거야." (원본 파괴! 🚨)