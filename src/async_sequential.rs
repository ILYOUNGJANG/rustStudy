use tokio::time::{sleep, Duration};
use std::time::Instant;

async fn fetch_user_id() -> u32 {
    println!("📡 [1단계] 사용자 ID 조회 중...");
    sleep(Duration::from_secs(2)).await; // 2초 대기
    println!("✅ ID 조회 완료: 777");
    777
}

// 💡 1단계의 결과값(user_id)을 받아서 실행되는 2단계 함수입니다!
async fn fetch_user_photos(user_id: u32) -> String {
    println!("📡 [2단계] ID {}번의 사진 목록 조회 중...", user_id);
    sleep(Duration::from_secs(2)).await; // 2초 대기
    println!("✅ 사진 목록 조회 완료!");
    format!("사진 A, 사진 B, 사진 C")
}

#[allow(dead_code)]
#[tokio::main]
pub async fn run() {
    //println!("=== 16-2장: 비동기 순차 실행 (의존성 있는 작업) ===\n");
    let start = Instant::now();

    // 1. 첫 번째 비동기 작업을 던지고 끝날 때까지 기다립니다.
    // 여기서 스레드가 멈추는 게 아니라, Tokio 엔진이 다른 일을 하러 갑니다.
    let id = fetch_user_id().await; 

    // 2. 첫 번째 작업이 완료되어 'id' 값을 얻어내면, 비로소 두 번째 작업에 넘겨줍니다.
    let photos = fetch_user_photos(id).await;

    // 3. 결과 확인 (2초 + 2초 = 총 4초가 걸립니다!)
    println!("\n🎉 모든 순차 작업 완료! 총 소요 시간: {:.2?}", start.elapsed());
    println!("📦 최종 결과: {}", photos);
}