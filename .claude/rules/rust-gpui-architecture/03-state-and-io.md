---
paths:
    - "crates/**/state/**"
    - "crates/**/services/**"
    - "crates/app/src/**"
---

# 상태와 I/O

상태는 쓰이는 범위에 가장 가깝게 둡니다. 멀리 둘수록 결합과 이해 비용이 커집니다.

## 범위별 위치

| 범위                  | 위치                                               | 예                         |
| --------------------- | -------------------------------------------------- | -------------------------- |
| view 하나 안          | view struct 의 필드                                | 펼침 여부, 드래그 중 좌표  |
| feature 안에서 공유   | `state/*_store.rs` 의 `Entity<T>`                  | 선택한 노드, 불러온 그래프 |
| 앱 전체               | `impl Global` 타입. `crates/app` 에서만 등록        | 테마, 설정 경로            |

- 전역 상태는 `cx.set_global` 로 `crates/app` 의 시작 코드에서만 등록합니다. feature 는 `cx.global::<T>()` 로 읽기만 합니다.
- 다른 feature 의 store 를 직접 참조하지 않습니다. 나눠 써야 하면 `app` 화면이 두 view 에 같은 `Entity` 를 넘기거나, 이벤트(`EventEmitter` · `cx.subscribe`)로 잇습니다.
- 전역 상태에 전부 넣지 않습니다. `ui` crate 에 상태를 두지 않습니다.

## 상태 변경과 다시 그리기

- 상태는 `entity.update(cx, |store, cx| ...)` 안에서만 바꾸고, 바꾼 쪽이 `cx.notify()` 를 부릅니다.
- 다른 entity 에 알릴 일은 `cx.emit(event)` 로 보내고, 받는 쪽이 `cx.subscribe` 로 반응합니다. 서로의 필드를 직접 고치지 않습니다.
- `subscribe` · `observe` 가 돌려주는 `Subscription` 은 view 필드에 보관합니다. 버리면 구독이 바로 끊깁니다.

## I/O

- 파일 · 네트워크 · 프로세스 I/O 는 feature crate 의 `services` 모듈에서만 합니다. `domain`, `ui`, `app` 은 하지 않습니다.
- 서비스 함수는 동사로 시작하고 다루는 도메인 타입 이름을 담습니다(`read_sessions`, `watch_session_files`, `spawn_claude_session`).
- 서비스는 `anyhow::Result` 를 돌려주고, 외부 포맷을 `domain` 타입으로 바꿔서 넘깁니다. 외부 포맷의 struct 는 `services` 밖으로 내보내지 않습니다.
- 막히는 작업은 `cx.background_spawn` 에서 돌리고, 결과는 `cx.spawn` 의 async 블록에서 `this.update(cx, ..)` 로 반영합니다. `render` 와 이벤트 핸들러에서 직접 I/O 를 하지 않습니다.
- `Task` 를 버리면 작업이 취소됩니다. 끝까지 돌려야 하면 필드에 보관하거나 `detach` 합니다.
