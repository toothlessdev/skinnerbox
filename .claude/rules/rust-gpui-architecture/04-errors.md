---
paths:
    - "crates/**/services/**"
    - "crates/**/views/**"
    - "crates/app/src/**"
---

# 실패 처리

외부 입력이 실패하면 앱 전체가 아니라 그 데이터를 보여 주는 구역만 오류를 보이게 합니다.

## 어디서 무엇을 씁니까

| 위치       | 실패 표현                                          |
| ---------- | -------------------------------------------------- |
| `domain`   | 규칙 위반은 `Result<T, 도메인 에러 enum>`           |
| `services` | `anyhow::Result<T>`. `context` 로 무엇을 하다 실패했는지 붙입니다 |
| view       | 상태 enum 의 실패 variant 로 바꿔서 그 구역에 보입니다 |

```rust
// (example) 불러오기 상태를 enum 으로 두고 실패도 화면 상태로 다룹니다
enum Loadable<T> {
    Loading,
    Ready(T),
    Failed(SharedString),
}
```

## 규칙

- 외부 입력(세션 기록, 설정 파일)을 읽다 실패해도 `panic` · `unwrap` · `expect` 하지 않습니다. 기록 한 줄이 깨졌으면 그 줄만 건너뛰고 건너뛴 수를 남깁니다.
- `unwrap` · `expect` 는 타입상 실패할 수 없는 곳에만 쓰고, `expect` 메시지에 그 이유를 적습니다.
- `detach_and_log_err` 는 실패해도 화면에 보일 필요가 없는 작업에만 씁니다. 사용자가 결과를 기다리는 작업은 실패를 상태로 돌려줍니다.
- 실패 구역에는 무엇이 실패했는지와 다시 시도할 방법을 보입니다.
