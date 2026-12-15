---
paths:
    - "**/*.rs"
---

# 함수 경계와 한 번에 읽는 양

판단 질문: 이 줄을 이해하려면 무엇을 같이 기억해야 합니까. 호출부에서 이름만 읽고 넘어갈 수 있습니까.

## 같이 기억할 것을 셉니다

한 줄을 이해하는 데 필요하지만 그 줄에 보이지 않는 것을 셉니다.

- 바깥 `if` · `match` · `for` 의 조건
- 뒤에서 다시 쓰이는 지역 변수
- 앞에서 값이 바뀐 `mut` 변수
- 앞 단계가 보장했다고 믿어야 하는 전제

`iter().filter(..).map(..)` 같은 관용구는 한 항목으로 셉니다. 4개쯤 넘으면 아래 순서로 줄입니다.

1. 변수 선언을 처음 쓰는 곳 바로 위로 옮깁니다.
2. `mut` 재할당을 없애고 새 이름으로 묶습니다(shadowing 포함).
3. 계산 중간 결과에 이름을 붙입니다.
4. `let ... else` 와 early return 으로 바깥 조건을 치웁니다.
5. 그래도 많으면 함수로 뺍니다.

## 함수로 빼는 기준

- 호출부에서 이름만 읽고 내부를 열지 않아도 될 때 뺍니다. 호출부가 하나여도 뺍니다.
- 한 함수 안의 줄은 같은 수준의 일을 말합니다. 흐름을 나열하는 함수에 문자열 파싱이나 좌표 계산을 섞지 않습니다.
- 뺀 함수가 바깥 지역 변수를 4개 넘게 받으면 경계를 다시 봅니다. 묶이는 값이면 struct 로 묶습니다.

```rust
// ✗ (example) 레이아웃 흐름을 읽는 동안 좌표 계산까지 따라가야 합니다
fn layout(&mut self, graph: &TaskGraph) {
    for (rank, nodes) in graph.ranks().enumerate() {
        for (index, node) in nodes.iter().enumerate() {
            let x = rank as f32 * (NODE_WIDTH + GAP_X);
            let y = index as f32 * (NODE_HEIGHT + GAP_Y) - nodes.len() as f32 * NODE_HEIGHT / 2.0;
            self.positions.insert(node.id, point(px(x), px(y)));
        }
    }
}

// ✓ (example) 흐름만 읽고, 좌표 규칙이 궁금할 때만 정의로 이동합니다
fn layout(&mut self, graph: &TaskGraph) {
    for (rank, nodes) in graph.ranks().enumerate() {
        for (index, node) in nodes.iter().enumerate() {
            self.positions.insert(node.id, node_origin(rank, index, nodes.len()));
        }
    }
}
```

## 빼지 않는 기준

- 결국 내부를 열어 봐야 호출부를 이해할 수 있으면 빼지 않습니다.
- `handle`, `process`, `helper`, `load_and_render` 처럼 뜻이 넓거나 일을 나열하는 이름밖에 떠오르지 않으면 경계를 다시 정합니다.
- 식 하나를 감싸는 함수는 이름이 식보다 많은 정보를 줄 때만 만듭니다.

## 클로저

- iterator 와 이벤트 리스너에 넘기는 클로저는 몇 줄로 끝냅니다. 길어지면 메서드로 빼고 `cx.listener(Self::on_click_node)` 처럼 넘깁니다.
- 클로저 안에 클로저를 3단 넘게 겹치지 않습니다.
- 함수 본문 중간에 `fn` 을 선언하지 않습니다. 필요하면 모듈 수준이나 `impl` 안으로 옮깁니다.
