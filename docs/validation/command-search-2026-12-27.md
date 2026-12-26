# 설정창의 명령 검색과 등록 · 2026-12-27

[CLIP STUDIO PAINT 커맨드 바 안내](https://help.clip-studio.com/en-us/manual_en/690_interface/Command_Bar.htm)의 기능 선택·추가 흐름과 [Photoshop Discover 안내](https://helpx.adobe.com/uk/photoshop/desktop/get-started/learn-the-basics/access-discover-panel.html)의 검색 진입 키를 참고했다.

## 조작

- 커맨드 바·퀵 메뉴·도구 순환 설정에서 Cmd/Ctrl+F를 누르면 명령 검색어를 교체할 수 있다. 환경설정에서는 왼쪽 분류 검색이 기본이다. 오른쪽 명령 검색에서 입력 중일 때는 그 검색어를 선택한다.
- 한글·영어 명칭과 별칭 외에 현재 지정한 키 조합도 검색한다. 명령 옆에 단축키를 표시한다. 도구 순환은 도구만 표시한다.
- 검색 결과는 ↑ ↓로 이동하고 Enter로 편집 중인 목록에 추가한다. 확인을 눌러야 설정이 적용된다. Esc는 입력한 검색어를 지우고, 빈 검색창에서 다시 누르면 설정을 취소한다.
- 등록 목록이나 검색어가 바뀔 때 결과를 다시 계산한다. 긴 목록은 화면에 보이는 범위와 그 주변 행만 그린다.

## 검증

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- settings::command_picker settings::tests settings::preferences_ui shortcuts::guide::tests --test-threads=1
```

macOS에서 위 범위의 검사 26개가 통과했다. 첫 검사에서 키 반복을 보내는 방식이 egui의 입력 처리와 달라 테스트를 수정했다. 키를 누른 채 Enter 입력을 두 번 보낸 뒤 떼는 경우 하나만 등록되며, 한글 확정에 쓴 Enter를 뗀 뒤 새로 누르면 정상 등록된다. 도구 순환에서 등록을 되돌렸을 때 검색 결과와 선택이 복원되는 경우도 포함했다.

[명령 검색 입력 검사](../../apps/parfait/src/settings/command_picker/tests/search.rs)에서 사용자 지정 단축키와 영어 별칭, 960×640 화면에서 큰 글꼴의 선택 행 가시성, Enter 키 반복, 검색 결과 없음, 16개 제한, 한글 조합과 두 검색칸 사이 포커스를 확인한다. 물리 키보드와 OS 한글 입력기, Windows와 Linux 화면은 별도 확인이 남았다.
