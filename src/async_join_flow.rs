use tokio::time::{sleep, Duration};
use std::time::Instant;

async fn save_to_hdd() -> bool {
    println!("💾 [하드] 사진 파일 저장 시작...");
    sleep(Duration::from_secs(3)).await; // 하드는 좀 느려서 3초!
    println!("✅ [하드] 저장 완료");
    true
}

async fn update_database() -> bool {
    println!("🗄️ [DB] 메타데이터 기록 시작...");
    sleep(Duration::from_secs(1)).await; // DB는 빨라서 1초!
    println!("✅ [DB] 기록 완료");
    true
}

#[allow(dead_code)]
#[tokio::main]
pub async fn run() {
    //println!("=== 17장: 복수 비동기 작업 후 후속 처리 ===\n");
    let start = Instant::now();

    // 1. 두 작업을 동시에 실행하고, 둘 다 끝날 때까지 기다립니다. (Join)
    // 💡 1초짜리 DB 작업이 먼저 끝나도, 3초짜리 하드 작업이 끝날 때까지 여기서 대기합니다.
    let (hdd_ok, db_ok) = tokio::join!(save_to_hdd(), update_database());

    // 2. [후속 처리] 두 결과가 모두 참(true)일 때만 다음 단계를 진행합니다.
    if hdd_ok && db_ok {
        println!("\n🎊 [후속 처리] 모든 작업이 성공했습니다!");
        println!("🔔 사용자 스마트폰으로 '백업 완료' 푸시 알림을 보냅니다.");
    } else {
        println!("\n🚨 일부 작업에 실패하여 복구를 시작합니다.");
    }

    println!("\n⌛ 총 소요 시간: {:.2?} (가장 긴 작업 시간만큼 걸림)", start.elapsed());
}