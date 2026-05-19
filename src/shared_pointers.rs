use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[allow(dead_code)]
pub fn run() {

    // 1. C++: std::shared_ptr<std::mutex<std::vector<string>>>
    // Rust: Arc가 Mutex를 품고, Mutex가 Vector(로그 저장소)를 품는 양파 껍질 구조!
    let nas_log = Arc::new(Mutex::new(Vec::new()));

    // 스레드 핸들을 모아둘 배열
    let mut handles = vec![];

    // 2. 3명의 가족(스레드)이 동시에 NAS에 접근한다고 가정합니다.
    for user_id in 1..=10 {
        // 🌟 핵심: 각 스레드에 들어갈 '출입증(Arc)'을 하나씩 복사해 줍니다.
        // 데이터가 복사되는 게 아니라, 참조 카운트만 +1 됩니다!
        let log_clone = Arc::clone(&nas_log);

        let handle = thread::spawn(move || {
            // 스레드 시작
            println!("👤 사용자 {}번: 사진 업로드 중...", user_id);
            thread::sleep(Duration::from_millis(10)); // 업로드 시간 시뮬레이션

            // 3. 자물쇠 열기! (lock 획득)
            // unwrap()은 락을 얻지 못하면 안전하게 프로그램을 종료시킵니다.
            let mut access_log = log_clone.lock().unwrap();
            
            // 💡 C++과 달리, 락을 얻어야만 push() 등 데이터를 만질 수 있습니다!
            access_log.push(format!("사용자 {}번 업로드 완료", user_id));
            
        }); // <-- 이 블록이 끝나는 순간, access_log가 소멸하면서 자물쇠(lock)가 자동으로 풀립니다! (C++의 lock_guard 역할)

        handles.push(handle);
    }

    // 4. 메인 스레드는 모든 가족의 업로드가 끝날 때까지 기다립니다. (C++의 join)
    for h in handles {
        h.join().unwrap();
    }

    // 5. 최종 결과 확인 (다시 자물쇠를 열고 확인합니다)
    println!("\n=== 📁 NAS 최종 업로드 로그 ===");
    let final_log = nas_log.lock().unwrap();
    for entry in final_log.iter() {
        println!("- {}", entry);
    }
}

////////////////////////////////////////////////////////////////////////////////
// use std::sync::Mutex;

// let m = Mutex::new(0);

// // 1. 기다리는 방식 (가장 일반적)
// // 다른 스레드가 쓰고 있으면 무한정 대기합니다.
// // unwrap()은 오직 '앞 스레드가 죽었을 때'만 프로그램을 종료시킵니다.
// let mut data = m.lock().unwrap(); 
// *data += 1;


// // 2. 기다리지 않고 튕겨내는 방식 (일영님이 찾으시던 것)
// // 누군가 쓰고 있으면 즉시 에러(Err)를 반환하고 넘어갑니다.
// match m.try_lock() {
//     Ok(mut data) => {
//         // 락을 즉시 얻었음!
//         *data += 1;
//     }
//     Err(_) => {
//         // 락을 못 얻었음! (기다리지 않고 바로 이쪽으로 빠짐)
//         println!("지금 다른 애가 쓰고 있네. 나중에 다시 올게!");
//     }
// }

////////////////////////////////////////////////////////////////////////////////
// use parking_lot::Mutex;
// use std::time::Duration;
// use std::sync::Arc;

// fn main() {
//     // 1. parking_lot의 Mutex를 생성합니다. (표준 Mutex와 사용법은 거의 똑같습니다)
//     let m = Arc::new(Mutex::new(0));

//     // 누군가 이미 락을 걸고 있다고 가정해 봅시다.
//     let _lock = m.lock(); 

//     // 🌟 2. 500밀리초(0.5초) 동안만 락을 기다려봅니다.
//     let timeout = Duration::from_millis(500);
    
//     match m.try_lock_for(timeout) {
//         Some(mut data) => {
//             // 0.5초 안에 락을 획득하는 데 성공!
//             *data += 1;
//             println!("락 획득 성공!");
//         }
//         None => {
//             // 0.5초가 지나도 앞사람이 안 나오면 미련 없이 포기하고 이쪽으로 빠집니다.
//             println!("500ms 기다렸는데 못 얻었네. 포기하고 다른 작업 하러 가야지!");
//         }
//     }
// }