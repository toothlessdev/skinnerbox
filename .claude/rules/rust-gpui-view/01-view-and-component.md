---
paths:
    - "crates/app/src/**"
    - "crates/ui/src/**"
    - "crates/features/*/src/**"
---

# view 와 컴포넌트

무엇을 선언하느냐에 따라 모양을 하나로 정합니다. 선언만 보고 상태가 있는 view 인지, 상태가 없는 컴포넌트인지 알 수 있게 합니다.

| 대상                  | 선언                                                     | 만드는 곳                 |
| --------------------- | -------------------------------------------------------- | ------------------------- |
| 화면 · 상태 있는 view | `pub struct FooView { .. }` + `impl Render for FooView`   | `cx.new(\|cx\| FooView::new(.., cx))` |
| 상태 없는 컴포넌트    | `#[derive(IntoElement)] pub struct Foo { .. }` + `impl RenderOnce for Foo` | 부모의 `render` 안에서 값으로 |
| 이벤트 핸들러         | `impl FooView` 의 `fn on_<event>(&mut self, ..)` 메서드    | `cx.listener(Self::on_<event>)` |

## view

- 생성자는 `fn new(.., cx: &mut Context<Self>) -> Self` 입니다. 구독과 백그라운드 작업은 생성자에서 시작하고 `Subscription` · `Task` 를 필드에 보관합니다.
- 필드는 그 view 에서 끝나는 UI 상태만 둡니다. 여러 view 가 함께 보는 값은 store(`Entity`)를 필드로 받습니다.
- `render` 가 길어지면 의미 단위(헤더, 캔버스, 상세 패널)로 `fn render_header(&self, ..) -> impl IntoElement` 메서드를 나누거나 컴포넌트로 뺍니다.

## 컴포넌트

- 2번 이상 쓰이거나 의미가 따로 서는 UI 조각은 컴포넌트로 뺍니다.
- 컴포넌트는 값과 콜백(`Box<dyn Fn(..)>`)만 받습니다. `Entity` 를 받지 않습니다.
- 필드가 많으면 builder 메서드(`.status(..)`, `.selected(..)`)로 받습니다. 필수 값만 `new` 의 인자로 받습니다.

## 파일 하나에 하나

- 파일 하나에 공개 struct 를 하나만 둡니다(`one-pub-struct-per-file`). 그 파일에서만 쓰는 작은 private 컴포넌트는 같은 파일에 둘 수 있습니다.
- 파일 이름은 타입 이름을 snake_case 로 옮깁니다(`02-files-and-names.md`).

## 제어권

|         | 부모가 소유                                     | 자식이 소유                                   |
| ------- | ----------------------------------------------- | --------------------------------------------- |
| 대상    | 여러 view 가 함께 보는 선택, 필터, 그래프 데이터 | 펼침, hover, 드래그 중 좌표처럼 안에서 끝나는 상태 |
| 모양    | store `Entity` 를 넘기거나 값과 콜백을 내려 줌   | view 필드에 두고 결과만 이벤트로 내보냄        |
