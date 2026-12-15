---
paths:
    - "**/*.rs"
---

# 제어 흐름과 조건식

판단 질문: 위에서 아래로 읽기만 하면 됩니까. 되돌아가서 따져 봐야 합니까.

## 흐름의 방향

- 실패와 예외를 먼저 걸러내고, 정상 흐름을 들여쓰기가 가장 얕은 곳에 둡니다.
- `Option` · `Result` 를 꺼낼 때는 `let ... else`, `?` 로 걸러냅니다. `if let` 을 겹쳐 쓰지 않습니다.
- `return` · `continue` · `break` 뒤에 `else` 를 쓰지 않습니다.
- 메서드 안에서 블록 중첩이 2단을 넘으면 early return 이나 함수 분리를 먼저 시도합니다.

```rust
// ✗ (example) 지금 어느 조건 안에 있는지 계속 기억해야 합니다
fn selected_session(&self) -> Option<&Session> {
    if let Some(node_id) = self.selected {
        if let Some(node) = self.graph.node(node_id) {
            if let Some(session_id) = node.session_id {
                return self.sessions.get(&session_id);
            }
        }
    }
    None
}

// ✓ (example) 위에서 아래로만 읽습니다
fn selected_session(&self) -> Option<&Session> {
    let node = self.graph.node(self.selected?)?;
    self.sessions.get(&node.session_id?)
}
```

## 조건식

- 괄호 묶음 앞의 부정 `!(a || b)` 는 풀어서 씁니다. 이름 하나에 붙는 `!is_done` 은 그대로 씁니다.
- 이름을 부정형으로 짓지 않습니다. `is_not_done` 대신 `is_done` 을 씁니다.
- 양쪽 분기가 모두 이어지는 `if` / `else` 는 긍정 조건을 앞에 둡니다.
- 조건이 3개 이상이거나 `&&` 와 `||` 가 섞이면 의미 단위로 이름을 붙인 `let` 으로 나눕니다.

```rust
// ✗ (example) 조건마다 뜻을 해석해야 합니다
if node.status == Status::Blocked && !node.dependencies.is_empty() || node.session_id.is_none() {}

// ✓ (example)
let is_waiting_on_dependency = node.status == Status::Blocked && !node.dependencies.is_empty();
let is_unassigned = node.session_id.is_none();
if is_waiting_on_dependency || is_unassigned {}
```

## 값 고르기

- 값을 고르는 `if` 식은 한 단계만 씁니다. 겹치면 `match` 나 early return 함수로 바꿉니다.
- 같은 값을 기준으로 3갈래 이상 나뉘면 `match` 를 씁니다.
- enum 의 `match` 에 `_` 를 쓰지 않고 모든 variant 를 적습니다. variant 가 늘면 고칠 곳이 컴파일 에러로 드러납니다.
- 상태를 `bool` 여러 개로 나타내지 않고 enum 으로 나타냅니다(`04-layout-and-complexity.md`).

## 식 하나에 일 하나

- `map` · `filter` · `any` · `find` 같은 iterator 콜백 안에서 바깥 상태를 바꾸지 않습니다. 부수 효과는 `for` 반복문이나 `for_each` 로 씁니다.
- 합계처럼 값 하나로 줄이는 계산은 `sum`, `count`, `max_by_key` 같은 표준 메서드를 씁니다.
- 컬렉션을 `fold` 로 조립하지 않습니다. `collect` 로 만들거나 `for` 반복문으로 씁니다.
- 찾기는 `iter().any`, `contains`, `find` 를 씁니다. `find(..).is_some()` 이나 `position` 을 우회해서 쓰지 않습니다.
