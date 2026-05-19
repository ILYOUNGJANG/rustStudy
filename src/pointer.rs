// 파일명: src/pointers.rs

// C++ 개발자를 위해 파괴자(Drop)를 달아둔 커스텀 구조체
pub struct BigData {
    pub name: String,
}

impl Drop for BigData {
    fn drop(&mut self) {
        println!("💥 [파괴자 실행] 힙(Heap)에서 '{}' 데이터가 안전하게 소멸되었습니다!", self.name);
    }
}

#[allow(dead_code)]
pub fn run() {
    //println!("=== 14장: 스마트 포인터 Box<T> ===");

    // 1. C++: std::unique_ptr<int> p = std::make_unique<int>(100);
    // Rust: 힙 메모리에 숫자 100을 할당!
    let heap_number = Box::new(100);
    println!("📦 힙에서 꺼낸 숫자: {}", heap_number);

    // 2. 스코프(블록)를 통한 메모리 자동 해제 테스트
    {
        println!("\n--- 🚪 임시 블록 진입 ---");
        
        // 힙 메모리에 구조체를 올립니다.
        let heap_data = Box::new(BigData { 
            name: String::from("NAS 모니터링 로그") 
        });
        
        println!("데이터 사용 중: {}", heap_data.name);
        println!("--- 🚪 임시 블록 끝 (이 직후에 메모리가 자동 해제됨!) ---");
    } // 👈 여기서 heap_data의 수명이 끝나면서 Box가 자동으로 힙 메모리를 폭파(Drop)시킵니다!

    println!("\n메인 함수가 종료됩니다.");
}