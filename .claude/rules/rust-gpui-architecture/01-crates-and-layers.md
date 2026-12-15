---
paths:
    - "Cargo.toml"
    - "crates/**"
---

# crate 와 레이어

코드를 쓰거나 구조를 바꿀 때 가장 먼저 따르는 규칙입니다. 이 폴더의 다른 문서와 부딪히면 이 문서가 우선합니다.

목표는 하나입니다. 무언가 바뀌었을 때 어느 crate 의 어느 파일을 고쳐야 하는지 예측할 수 있어야 합니다.

## 레이어

레이어마다 crate 를 나눕니다. Cargo 는 `Cargo.toml` 에 선언하지 않은 crate 를 import 하지 못하게 하므로, 의존 방향은 lint 가 아니라 컴파일러가 막습니다.

| 경로                                | package                        | 맡는 일                                                                  |
| ----------------------------------- | ------------------------------ | ------------------------------------------------------------------------ |
| `crates/app`                        | `skinnerbox`                   | 진입점(`main.rs`)과 화면(`screens/`) 조합, 전역 상태 등록                 |
| `crates/cli`                        | `skinnerbox-cli`               | 에이전트가 쓰는 명령(`skinnerbox-graph`). GPUI 가 없습니다                 |
| `crates/features/<domain>-<verb>`   | `skinnerbox-<domain>-<verb>`   | 사용자 행동 단위. 외부 I/O, 백그라운드 작업, 그 기능의 view 와 상태      |
| `crates/domain`                     | `skinnerbox-domain`            | 도메인 타입과 순수 규칙(그래프, 세션, 상태 계산). GPUI 와 I/O 가 없습니다 |
| `crates/ui`                         | `skinnerbox-ui`                | 도메인 말이 없는 GPUI 컴포넌트, 테마, 캔버스 도구                         |
| `xtask`                             | `xtask`                        | 개발 도구(`cargo xtask lint`). 앱 코드가 아닙니다                         |

새 feature crate 는 `crates/features/<domain>-<verb>/` 에 만들고, 루트 `Cargo.toml` 의 `members` 에 경로를 추가합니다.

## 의존 방향

```
app, cli → features → domain
  ↘      ↘
     ui
```

| crate     | 의존해도 되는 workspace crate | 의존하면 안 되는 것                  |
| --------- | ----------------------------- | ------------------------------------ |
| app       | features, domain, ui          |                                      |
| cli       | features, domain              | `gpui`, `gpui_platform`, ui          |
| features  | domain, ui                    | 다른 feature crate                   |
| domain    | 없음                          | `gpui`, `gpui_platform`, 모든 crate  |
| ui        | 없음                          | domain 을 포함한 모든 workspace crate |

- `cargo xtask layers` 가 이 표를 검사합니다.
- feature 끼리 기능을 나눠 써야 하면 도메인 개념은 `domain` 으로 내리고, 화면 조각이면 `ui` 로 올리고, 둘 다 아니면 `app` 의 화면에서 조합합니다.
- `ui` 컴포넌트에 도메인 값이 필요하면 도메인 타입을 받지 않고, 화면에 필요한 값(문자열, 색, 콜백)만 받습니다.

## domain 의 모듈

`crates/domain/src/<entity>/` 로 나눕니다. 각 모듈은 타입 · 도메인 규칙 · 순수 함수 순서로 담습니다.

- `domain` 은 직렬화(`serde`) 같은 순수 라이브러리만 씁니다.
- 파일 · 네트워크 · 프로세스 · 시계(`SystemTime::now`)를 직접 읽지 않습니다. 필요한 값은 인자로 받습니다.

## 반드시 지키는 것

- `main.rs` 는 앱을 띄우고 첫 창을 여는 일만 합니다.
- 화면(`crates/app/src/screens/*_screen.rs`)은 feature view 를 배치만 합니다. 데이터를 읽거나 규칙을 계산하지 않습니다.
- 외부 I/O 는 feature crate 의 `services` 모듈에서만 합니다(`03-state-and-io.md`).
- 위치가 애매하면 감으로 두지 말고 `02-files-and-names.md` 로 정합니다.
