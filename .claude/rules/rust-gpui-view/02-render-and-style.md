---
paths:
    - "crates/app/src/**"
    - "crates/ui/src/**"
    - "crates/features/*/src/**"
---

# render 와 스타일 체인

## render 는 그리기만 합니다

- `render` 안에서 상태를 바꾸거나, I/O 를 하거나, `cx.notify()` 를 부르지 않습니다. 다시 그리기가 끝없이 반복됩니다.
- 상태 변경은 `cx.listener` 로 넘긴 이벤트 핸들러에서 하고, 그 핸들러가 `cx.notify()` 를 부릅니다.
- 화면에 보일 값의 계산은 `domain` 의 순수 함수로 내립니다. `render` 에는 배치만 남깁니다.

## div 대신 이름 있는 요소

GPUI 에는 HTML 태그가 없고 모든 상자가 `div` 입니다. 대신 `skinnerbox_ui::semantic` 의 요소로 상자가 무엇인지 이름을 붙입니다. 이름 있는 요소는 접근성 역할(AccessKit `Role`)도 함께 붙여서, 화면 낭독기와 접근성 검사 도구가 화면의 부분을 구분합니다.

| 요소                    | HTML 로 치면         | 역할            | 쓰는 곳                          |
| ----------------------- | -------------------- | --------------- | -------------------------------- |
| `h_flex()` · `v_flex()` | `div` + flex         | 없음            | 의미 없는 가로 · 세로 배치       |
| `region(id, label)`     | `section`            | `Region`        | 이름 붙은 화면 영역(캔버스)      |
| `header(id)` · `footer(id)` | `header` · `footer` | `Header` · `Footer` | 카드 · 패널의 위 · 아래 줄   |
| `heading(id)`           | `h1`~`h6`            | `Heading`       | 제목                             |
| `paragraph(id)`         | `p`                  | `Paragraph`     | 설명 문단                        |
| `nav(id, label)`        | `nav`                | `Navigation`    | breadcrumb 처럼 위치를 옮기는 링크 |
| `toolbar(id, label)`    | `menu`               | `Toolbar`       | 확대 · 축소 같은 버튼 묶음       |
| `aside(id, label)`      | `aside`              | `Complementary` | 오른쪽 drawer                    |
| `article(id, label)`    | `article`            | `Article`       | 노드 카드처럼 혼자 서는 항목     |
| `list` · `list_item`    | `ul` · `li`          | `List` · `ListItem` | 목록                         |
| `log(id, label)`        | `ol` + `aria-live`   | `Log`           | 대화처럼 시간순으로 쌓이는 메시지 |
| `status(id)`            | `output`             | `Status`        | 개수 · 진행률 요약               |

- `div().flex()` 를 쓰지 않습니다. 배치만 필요하면 `h_flex()` · `v_flex()` 를, 의미가 있으면 위 표의 요소를 씁니다(`prefer-flex-helpers`).
- 장식만 하는 상자(카드 바깥 테두리, 구분선)는 `div()` 로 둡니다.
- 역할에는 element id 가 필요합니다. id 는 부모 id 아래에서만 겹치지 않으면 됩니다(`"card-header"`).

## 중첩 깊이

- 요소 트리를 `.child(...)` 안으로 네 단 넘게 넣지 않습니다(`max-element-nesting`). 들여쓰기만 봐서는 어느 괄호가 어느 상자를 닫는지 따라갈 수 없습니다.
- 넘으면 안쪽 덩어리를 `render_header` 같은 `render_*` 메서드나 컴포넌트로 빼고 이름을 붙입니다. 이름이 붙으면 `render` 는 화면의 목차처럼 읽힙니다.

## 스타일 체인 순서

Tailwind 클래스처럼 메서드 체인도 같은 순서로 씁니다. 순서가 같으면 두 요소의 차이가 바로 보입니다.

1. 식별 · 상호작용 준비: `.id(..)`, `.key_context(..)`, `.track_focus(..)`
2. 배치: `.flex()`, `.flex_col()`, `.grid()`, `.absolute()`, `.relative()`
3. 정렬: `.items_center()`, `.justify_between()`
4. 위치와 크기: `.top(..)`, `.left(..)`, `.size_full()`, `.w(..)`, `.h(..)`
5. 간격: `.gap_*()`, `.p_*()`, `.m_*()`
6. 테두리와 모양: `.border_1()`, `.border_color(..)`, `.rounded_*()`, `.shadow_*()`
7. 배경: `.bg(..)`
8. 글자: `.text_*()`, `.text_color(..)`, `.font_*()`
9. 상태 스타일: `.hover(..)`, `.active(..)`, `.when(..)`, `.when_some(..)`
10. 이벤트: `.on_click(..)`, `.on_mouse_down(..)`, `.on_drag(..)`
11. 자식: `.child(..)`, `.children(..)`

## 조건부 스타일

- 조건에 따라 바뀌는 스타일은 `.when(condition, |this| ..)` 와 `.when_some(option, |this, value| ..)` 로 씁니다. `if` 로 요소를 두 번 만들지 않습니다.
- 같은 조건에 `.when` 을 여러 번 쓰지 않고 하나로 묶습니다.
- 상태에 따라 색이 바뀌면 `match` 로 색을 고르는 함수를 `ui::theme` 에 두고 체인에는 결과만 넘깁니다.

```rust
// (example)
div()
    .id(node.id)
    .flex()
    .flex_col()
    .p_3()
    .border_1()
    .border_color(theme::border())
    .rounded_lg()
    .bg(theme::surface())
    .when(is_selected, |this| this.border_color(theme::accent()))
    .on_click(cx.listener(Self::on_click_node))
    .child(TaskNodeTitle::new(node.title.clone()))
```

## 색과 크기

- 색, 간격, 글꼴 크기는 `skinnerbox_ui::theme` 에서 가져옵니다. 화면 코드에 `rgb(0x..)` 를 직접 쓰지 않습니다.
