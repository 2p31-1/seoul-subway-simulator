//! Metal 셰이더 언어의 판에 상한을 둔다.
//!
//! wgpu는 OS가 아는 가장 새 판으로 컴파일한다. 새 판일수록 표준 헤더의 텍스처 템플릿이 커서, 소스를
//! 처음 컴파일하는 시간이 몇 배 길다. `texture2d<float>`를 적기만 해도 4.0은 150 ms쯤 쓴다. wgpu에는
//! 판을 고르는 설정이 없어 값을 받는 자리에서 낮춘다. naga는 wgpu가 고른 원래의 판으로 검사하므로,
//! 상한보다 새 기능을 쓰면 빌드나 시뮬레이터가 아니라 실기기의 컴파일러에서야 실패한다.
use objc2::{
    msg_send,
    rc::Retained,
    runtime::{AnyClass, AnyObject, Imp, Sel},
    sel,
};
use std::sync::{Once, OnceLock};

/// 무게중심 좌표(`[[barycentric_coord]]`)를 조각 셰이더에서 읽을 수 있는 첫 판. macOS는 2.2지만 iOS는
/// 2.3이다. 시뮬레이터의 GPU는 이 기능이 없다고 알려, 이 값이 낮아도 시뮬레이터에서는 드러나지 않는다.
const NEWEST: usize = if cfg!(target_os = "ios") { 2 << 16 | 3 } else { 2 << 16 | 2 };

type Set = unsafe extern "C-unwind" fn(&AnyObject, Sel, usize);
static PLAIN: OnceLock<Set> = OnceLock::new();

unsafe extern "C-unwind" fn set(options: &AnyObject, name: Sel, version: usize) {
    // SAFETY: 바꾸기 전의 메서드를 받은 그대로 부른다. 낮은 판을 청하면 그대로 둔다.
    unsafe { PLAIN.get().expect("set before the method was replaced")(options, name, version.min(NEWEST)) }
}

fn options() -> Retained<AnyObject> {
    let class = AnyClass::get(c"MTLCompileOptions").expect("Metal");
    // SAFETY: 공개된 초기화다.
    unsafe { msg_send![class, new] }
}

/// 이 뒤로 만드는 셰이더에 상한을 건다. 여러 번 불러도 한 번만 한다.
pub fn limit() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        // 이름으로 찾은 클래스는 껍데기다. 속성은 만들어진 객체의 클래스에 있다.
        let options = options();
        let method = options.class().instance_method(sel!(setLanguageVersion:)).expect("languageVersion");
        // SAFETY: 이 메서드는 공개된 속성 `MTLLanguageVersion languageVersion`을 적으며 값은 NSUInteger다.
        // 원래 것을 남긴 뒤에 서명이 같은 함수로 바꾼다.
        unsafe {
            PLAIN.set(std::mem::transmute::<Imp, Set>(method.implementation())).expect("only once");
            method.set_implementation(std::mem::transmute::<Set, Imp>(set));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newer_versions_are_lowered_and_older_ones_stay() {
        limit();
        limit();
        for (asked, got) in [(4 << 16, NEWEST), (NEWEST, NEWEST), (2 << 16, 2 << 16)] {
            // SAFETY: 공개된 속성만 부른다.
            let version: usize = unsafe {
                let options = options();
                let _: () = msg_send![&options, setLanguageVersion: asked];
                msg_send![&options, languageVersion]
            };
            assert_eq!(version, got);
        }
    }
}
