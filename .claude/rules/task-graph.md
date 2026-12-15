# 작업 그래프 갱신

이 저장소의 진행 상황은 `.skinnerbox/graph.json` 에 있고, skinnerbox 앱이 그 파일을 노드 그래프로 보여 줍니다. 작업하는 에이전트는 그래프를 직접 편집하지 않고 `skinnerbox-graph` 명령으로 갱신합니다.

```bash
cargo run -q -p skinnerbox-cli -- show
cargo run -q -p skinnerbox-cli -- status graph-view/persist in_progress
cargo run -q -p skinnerbox-cli -- add session-run/stream --title "stream-json 표시" --depends-on agent
cargo run -q -p skinnerbox-cli -- link session-run <session-id>
```

- 노드 경로는 위 그래프부터 id 를 `/` 로 이은 것입니다(`graph-view/persist`).
- 작업을 시작하면 그 노드를 `in_progress` 로, 끝나면 `done` 으로 바꿉니다. 막히면 `blocked` 로 두고 이유를 사용자에게 알립니다.
- 새로 생긴 하위 작업은 `add` 로 그 노드 아래에 넣습니다. 상태 이름은 `todo`, `in_progress`, `blocked`, `done`, `failed` 입니다.
- 사용자가 지시하지 않은 노드를 지우지 않습니다.
