---
paths:
    - "crates/**"
---

# 모듈 구조와 파일 이름

경로와 파일 이름만 보고 역할을 알 수 있게 합니다. 정해진 모듈 이름 밖의 모듈을 만들지 않습니다.

## feature crate 의 모듈

```
crates/features/<domain>-<verb>/src/
  lib.rs        공개할 view 와 상태 타입만 pub use 합니다
  views/        상태를 가진 view(Entity + Render)
  components/   상태가 없는 컴포넌트(RenderOnce)
  state/        여러 view 가 나눠 쓰는 상태 모델(Entity)
  services/     파일 · 네트워크 · 프로세스 I/O
  actions.rs    키보드 · 메뉴 action 정의(필요할 때만)
```

### feature 이름

`<domain>-<verb>` 로 짓습니다. 도메인 자리는 `crates/domain/src/` 의 모듈 이름(단수)을 그대로 씁니다. 동사는 아래에서 고릅니다.

| 동사     | 쓰는 때                                     | 예             |
| -------- | ------------------------------------------- | -------------- |
| `view`   | 데이터를 읽어서 보여 줍니다                 | `graph-view`   |
| `search` | 검색어나 필터로 대상을 찾습니다             | `session-search` |
| `create` | 새로 만듭니다                               | `task-create`  |
| `update` | 이미 있는 것을 고칩니다                     | `task-update`  |
| `delete` | 지웁니다                                    | `task-delete`  |
| `run`    | 외부 프로세스나 세션을 시작 · 이어서 실행합니다 | `session-run`  |

같은 도메인과 동사로 둘 이상 필요하면 뒤에 구분하는 말을 붙입니다(`graph-view-minimap`). 처음부터 붙이지 않습니다.

## app crate

```
crates/app/src/
  main.rs           앱 실행과 첫 창 열기
  globals.rs        전역 상태 등록(필요할 때만)
  screens/
    mod.rs
    <name>_screen.rs
```

## ui crate

```
crates/ui/src/
  theme.rs          색, 간격, 글꼴 크기
  components/       버튼, 배지, 카드 같은 범용 컴포넌트
  canvas/           팬 · 줌, 선 그리기 같은 그래프 캔버스 도구
```

## 파일 이름

- 모듈 파일과 폴더는 `snake_case` 입니다. crate 폴더와 package 이름만 `kebab-case` 입니다.
- 파일 하나에 공개 struct(구현체)를 하나만 둡니다. domain 모델도 같습니다. 파일 이름은 그 타입 이름을 snake_case 로 옮깁니다(`TaskNodeCard` → `task_node_card.rs`). ast-grep `one-pub-struct-per-file` 이 검사합니다.
- 그 struct 의 `impl` 블록, 그 struct 만 쓰는 private 보조 타입, 그 struct 가 내보내는 이벤트 · 종류 enum 은 같은 파일에 둡니다.
- 역할은 접미사로 드러냅니다.

| 대상            | 타입 이름     | 파일                       |
| --------------- | ------------- | -------------------------- |
| 화면            | `*Screen`     | `screens/*_screen.rs`      |
| 상태 있는 view  | `*View`       | `views/*_view.rs`          |
| 컴포넌트        | 명사          | `components/*.rs`          |
| 상태 모델       | `*Store`      | `state/*_store.rs`         |
| 서비스          | 동사로 시작하는 함수 | `services/*.rs`     |
| 전역 상태       | `*Global` 없이 명사 + `impl Global` | `globals.rs` 또는 해당 모듈 |

- view · 컴포넌트 · 서비스 이름은 다루는 도메인 타입 이름으로 시작하거나 끝냅니다. `TaskNode` 를 다루면 `TaskNodeCard`, `read_task_nodes` 입니다. 타입 이름 일부만 떼어 쓰지 않습니다.
- `mod.rs` 는 하위 모듈 선언만 담습니다.
