---
paths:
    - "**/*.rs"
---

# 이름과 인터페이스의 예측 가능성

판단 질문: 이름과 시그니처만 보고 한 예상과 실제 동작이 같습니까.

## 이름이 약속한 일만 합니다

- `get`, `find`, `is`, `has`, `calculate` 로 시작하는 함수는 조회와 계산만 합니다. `&mut self` 를 받지 않습니다.
- 상태 변경, 이벤트 발행(`cx.emit`), 다시 그리기(`cx.notify`), 파일 쓰기처럼 이름에 없는 부수 효과를 넣지 않습니다.
- 부수 효과가 필요하면 호출부로 올리거나, 일이 드러나는 이름(`open_node`, `select_session`)으로 묶습니다.

## 이름과 뜻을 맞춥니다

- 정의로 이동하지 않아도 뜻을 알 수 있게 짓습니다. `res`, `flag` 대신 `scan_result`, `should_retry` 를 씁니다.
- 같은 동사는 코드베이스 안에서 같은 뜻으로 씁니다. `find_*` 가 `Option` 을 돌려주면 새 `find_*` 도 `Option` 을 돌려줍니다.
- 한 모듈 안에서 실패 표현(`Option`, `Result`, `panic`)을 섞지 않습니다.
- Rust API Guidelines 의 이름 관례를 따릅니다. 변환은 `as_` · `to_` · `into_`, 생성자는 `new` · `with_*`, 술어는 `is_` · `has_` 입니다.

## 호출부에서 읽히는 인터페이스

- 호출부에서 뜻을 알 수 없는 `bool` 인자를 받지 않습니다. enum 으로 바꾸거나 함수를 나눕니다. 이미 있는 API 에 넘길 때는 이름 붙은 변수에 담아 넘깁니다.
- 인자가 4개를 넘으면 함께 다니는 값을 struct 로 묶습니다.
- 공용 crate(`skinnerbox-ui`)의 이름에 특정 도메인 말을 넣지 않습니다.

```rust
// ✗ (example) true 가 무엇인지 정의를 봐야 합니다
graph_view.focus(node_id, true);

// ✓ (example)
graph_view.focus(node_id, FocusScroll::IntoView);
```

## 찾을 수 있는 위치

- 파일 이름은 그 파일의 주요 타입 이름을 snake_case 로 옮긴 것입니다(`node_card.rs` → `NodeCard`).
- `utils`, `common`, `helpers` 같은 넓은 모듈에 넣기 전에 도메인 모듈에 둘 수 있는지 먼저 봅니다.
- 위치는 `.claude/rules/rust-gpui-architecture/02-files-and-names.md` 를 따릅니다.
