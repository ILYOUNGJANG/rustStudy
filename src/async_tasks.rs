use tokio::time::{sleep, Duration};
use std::time::Instant;

// 1. async 키워드를 붙이면 이 함수는 'Future(미래에 완료될 약속)'를 반환합니다.
async fn fetch_nas_data(server_name: &str) -> String {
    println!("📡 [{}] 서버에 데이터 요청 중...", server_name);
    
    // 🚨 수사관의 경고: std::thread::sleep 이 아닙니다!
    // .await를 붙이면 "나 2초 동안 기다려야 하니까, 엔진(Tokio)아 딴 일 하고 있어!" 하고 양보합니다.
    sleep(Duration::from_secs(2)).await; 
    
    println!("✅ [{}] 응답 완료!", server_name);
    format!("{}의 사진 데이터", server_name)
}

// 2. 비동기 함수를 실행하려면 Tokio 엔진(런타임)이 필요합니다.
// C++의 int main()에 비동기 루프를 씌워주는 매크로입니다.
#[allow(dead_code)]
#[tokio::main]
pub async fn run() {
    // println!("=== 16장: 비동기(Async)와 Tokio ===\n");
    let start = Instant::now(); // 타이머 시작!

    println!("🏃‍♂️ 3대의 서버에 동시 요청을 시작합니다...\n");

    // 3. tokio::join! 매크로
    // C++의 std::async처럼 여러 작업을 동시에 던져놓고, 모두 끝날 때까지 기다립니다.
    let (data1, data2, data3) = tokio::join!(
        fetch_nas_data("MacMini_M4"),
        fetch_nas_data("Raspberry_Pi"),
        fetch_nas_data("Synology")
    );

    // 4. 결과 확인 (6초가 아니라 2초가 걸려야 정상입니다!)
    println!("\n🎉 모든 통신 완료! 총 소요 시간: {:.2?}", start.elapsed());
    println!("📦 수신된 데이터: {}, {}, {}", data1, data2, data3);
}