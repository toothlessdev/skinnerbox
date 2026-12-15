---
paths:
    - "Cargo.toml"
    - "clippy.toml"
    - "sgconfig.yml"
    - "lint/**"
    - "xtask/**"
    - ".claude/hooks/**"
---

# lint 도구와 규칙의 위치

규칙은 가장 싼 도구가 강제하게 둡니다. 컴파일러가 막을 수 있으면 lint 를 만들지 않습니다.

| 도구                | 맡는 일                                   | 설정                                          |
| ------------------- | ----------------------------------------- | --------------------------------------------- |
| 컴파일러 · Cargo    | crate 의존 방향, enum 분기 누락, 불변 인자 | `Cargo.toml` 의 crate 구조                    |
| Clippy              | 함수 크기, 중첩, 흐름, 표준 API           | `[workspace.lints.clippy]`, `clippy.toml`     |
| ast-grep            | 이름, 조건식 모양, 레이어별 금지 호출     | `sgconfig.yml`, `lint/rules/*.yml`            |
| `cargo xtask layers`| crate 레이어 표 검사                      | `xtask/src/layers.rs`                         |
| 문서                | 도구로 판정하기 어려운 규칙               | `.claude/rules/**`                            |

## 실행

```bash
cargo xtask lint
```

`cargo fmt --check`, `cargo clippy -D warnings`, `ast-grep scan --error`, `ast-grep test`, `cargo xtask layers` 를 차례로 돌립니다.

Claude 가 `.rs` 파일을 고치면 `.claude/hooks/rust-lint.sh` 가 그 파일에 `rustfmt` 와 `ast-grep scan` 을, 그 파일의 package 에 `cargo clippy` 를 돌립니다. 문제가 있으면 exit 2 로 돌려보내므로 같은 턴에 고칩니다. `lint/` 의 규칙 파일을 고치면 `ast-grep test` 를 돌립니다.

## 규칙을 추가할 때

- ast-grep 규칙을 추가하면 `lint/tests/<id>-test.yml` 에 통과해야 하는 예(valid)와 걸려야 하는 예(invalid)를 같이 씁니다.
- 규칙의 `note` 에 근거 문서 경로를 적습니다.
- 임계값을 바꾸면 위반 코드를 일부러 만들어 실제로 걸리는지 확인합니다. 통과했다는 것만으로는 규칙이 동작한다는 근거가 되지 않습니다.

## 임계값

| 원래 규칙                | Clippy lint                | 값 | 차이                                                   |
| ------------------------ | -------------------------- | -- | ------------------------------------------------------ |
| `max-params` 4           | `too_many_arguments`       | 4  | `self` 도 하나로 셉니다                                |
| `max-lines-per-function` 80 | `too_many_lines`        | 80 |                                                        |
| `complexity` 10          | `cognitive_complexity`     | 10 | 같은 함수에서 Clippy 점수가 더 낮게 나옵니다           |
| `max-depth` 2            | `excessive_nesting`        | 4  | `impl` 과 `fn` 블록도 셉니다. 자유 함수는 한 단 더 허용됩니다 |
| `max-nested-callbacks` 3 | `excessive_nesting`        | 4  | 클로저 블록도 같은 값으로 셉니다                       |

## ESLint 커스텀 규칙 대응표

출발점이 된 React 프로젝트의 ESLint 커스텀 규칙 62개를 어디로 옮겼는지 정리합니다.

| 옮긴 곳         | 규칙                                                                                                       | 이 저장소에서                                                                |
| --------------- | ---------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------- |
| 컴파일러 · Cargo | `layer-boundaries`, `slice-boundaries`, `no-domain-terms-in-shared`                                       | crate 분리. 선언하지 않은 crate 는 import 할 수 없고 `xtask layers` 가 표를 검사 |
| 컴파일러        | `filename-case`, `component-function-declaration`                                                         | rustc `non_snake_case`, `Render` · `RenderOnce` trait                        |
| Clippy          | `no-else-after-exit`, `no-nested-function-declaration`, `prefer-standard-search-api`                      | `redundant_else` · `needless_return`, `items_after_statements`, `search_is_some` · `manual_find` |
| ast-grep        | `no-boolean-literal-argument`, `no-collection-building-reduce`, `no-complex-condition`, `no-mutation-in-callback`, `no-negated-group`, `no-negative-boolean-name`, `no-side-effect-in-query-function`, `no-vague-name` | 같은 이름의 `lint/rules/*.yml`. 조회 함수의 부수 효과는 `&mut self` 로 판정 |
| ast-grep        | `no-direct-http`, `app-providers`                                                                          | `no-io-outside-features`, `no-global-outside-app`                            |
| ast-grep        | `one-component-per-file`                                                                                   | `one-pub-struct-per-file`: 파일 하나에 공개 struct 하나                       |
| 미룸(xtask)     | `file-placement`, `filename-matches-export`, `domain-model-order`, `entry-mount-only` | 지금은 문서로 지킵니다. 파일이 쌓이면 `syn` 으로 파일을 읽는 xtask 검사로 만듭니다 |
| 미룸(문서)      | `blank-line-after-guard`, `prefer-switch`, `hook-callback-arrow`, `context-file-convention`, `service-function-name`, `state-management-imports` | 각각 `04-layout-and-complexity`, `02-flow-and-conditions`, `rust-gpui-view/01`, `03-state-and-io` |
| ast-grep        | (원본 없음)                                                                                                | `prefer-flex-helpers`, `max-element-nesting`, `no-notify-in-render`: GPUI 화면 코드에만 있는 규칙 |
| 미룸(문서)      | `class-group-order`, `cn-argument-order`, `conditional-object-syntax`, `unique-condition-key`             | `rust-gpui-view/02-render-and-style` 의 체인 순서와 `.when` 규칙. 체인 순서 lint 는 나중에 만듭니다 |
| 버림            | `class-group-split`, `no-split-single-classes`, `no-trivial-cn`                                           | 클래스 문자열이 없어서 대상이 없습니다                                       |
| 버림            | `component-props-interface`, `default-export-only-for-screens`, `jsx-file-extension`, `hook-call-grouping` | TypeScript · JSX · React hook 에만 있는 개념입니다                           |
| 버림            | `app-routes`, `domain-routes`, `route-index-exports`, `route-index-type-import`, `route-jsx-placement`, `test-routing` | GPUI 에는 URL 라우터가 없습니다. 화면은 `app/src/screens` 에 둡니다 |
| 버림            | `suspense-placement`, `suspense-query-only`, `http-boundary-around-suspense`, `query-hook-placement`, `current-user-context-in-container` | Suspense · 에러 경계 대신 `Loadable` 상태 enum 을 씁니다(`04-errors.md`) |
| 버림            | `query-key-factory`, `no-inline-query-key`, `query-key-includes-params`, `service-has-keys`, `mock-matches-service`, `schema-file-convention`, `nuqs-parser-options`, `nuqs-replace-history`, `sort-param-via-hook`, `sort-keys-in-domain-model`, `no-client-sort` | TanStack Query · nuqs · zod · 서버 정렬에 묶인 규칙입니다 |

ESLint 기본 규칙 중 `no-negated-condition` 은 Clippy `if_not_else`, `switch-exhaustiveness-check` 는 컴파일러와 Clippy `wildcard_enum_match_arm`, `no-param-reassign` 은 Rust 의 불변 인자가 대신합니다.
