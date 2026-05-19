// 파일명: src/traits.rs

// 1. 자격증(Trait) 발급! (C++의 순수 가상 클래스 역할)
pub trait PowerControl {
    fn power_on(&self);  // 내용물(바디)이 없습니다! 명세서만 존재함.
    fn power_off(&self);
}

// 2. 완전히 다르게 생긴 두 구조체(기기) 생성
pub struct MacMini {
    pub os_version: String,
}

pub struct RaspberryPi {
    pub is_overclocked: bool,
}

// 3. 자격증 취득! (C++의 상속 후 override 구현과 같음)
impl PowerControl for MacMini {
    fn power_on(&self) {
        println!("🍎 [Mac Mini] macOS {} 부팅 중... (우아한 시동음 둥~)", self.os_version);
    }
    fn power_off(&self) {
        println!("🍎 [Mac Mini] 시스템을 안전하게 종료합니다.");
    }
}

impl PowerControl for RaspberryPi {
    fn power_on(&self) {
        let status = if self.is_overclocked { "🔥오버클럭 모드" } else { "기본 모드" };
        println!("🍓 [Raspberry Pi] 리눅스 부팅 중... ({})", status);
    }
    fn power_off(&self) {
        println!("🍓 [Raspberry Pi] 전원 차단! (LED 꺼짐)");
    }
}

// 🌟 4. C++의 템플릿(Template) 함수 역할!
// "PowerControl 자격증(Trait)을 가진 녀석이면 누구든 들어올 수 있다!"
pub fn reboot_device(device: &impl PowerControl) {
    println!("--- 🔄 재부팅 시퀀스 시작 ---");
    device.power_off();
    device.power_on();
    println!("----------------------------\n");
}

#[allow(dead_code)]
pub fn run() {    

    let my_server = MacMini { os_version: "14.2 Sonoma".to_string() };
    let my_nas = RaspberryPi { is_overclocked: false };

    // 완전히 다른 타입이지만, 같은 함수에 던져넣을 수 있습니다!
    reboot_device(&my_server);
    reboot_device(&my_nas);
}