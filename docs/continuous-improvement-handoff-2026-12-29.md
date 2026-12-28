# Parfait 외부 브러시·설정 인계 — 2026년 12월 29일

12월 28일 14시 39분부터 29일 02시 39분까지의 개발 회차다. [이전 인계](continuous-improvement-handoff-2026-12-28.md) 이후 `37164d2`에서 시작해 코드와 예제를 `dfcc94e`까지 48회 병합했다. 원격 main에서 같은 커밋을 확인한 뒤 이 인계 문서를 작성했다. [전체 작업표](brush-workflow-2026-12-28.md#작업표)에는 기능별 지원 범위와 검사, 화면이 있다.

## 처음 실행할 때

![파일 형식 검색, 색상표·단축키·설정·스킨·배치 버튼과 브러시 파일 선택](images/filetools-2026-12-29.png)

**파일 → 가져오기 → 파일 형식·가져오기 도구**에서 확장자나 앱 이름을 검색한다. 커맨드 바나 단축키 설정에서 **파일 형식**을 찾아 자주 쓰는 위치에 넣어도 된다. 작업 중인 그림은 그대로 두고 다음을 확인할 수 있다.

1. [꽃잎 APNG](samples/Petals.apng)와 [VBR 예제](samples/vbr)를 보조 도구 위로 함께 끌어 놓는다. 목록에서 모양과 획을 바꿔 보고 우클릭이나 F8로 하나만 선택한다. Shift+F8로 이전 선택을 복원한다. [파일을 더 추가하거나 마지막 추가만 취소](brush-workflow-2026-12-28.md#검토-중-파일-추가)할 수 있다.
2. 브러시를 설치하지 않고 시험하려면 **F7**로 [변환](brush-workflow-2026-12-28.md#등록-없이-브러시-변환)을 열고 새 파일로 저장한다. 팁 하나는 PNG·GBR·PBRUSH로, 묶음은 ZIP·GIH·PNG 시트로 내보낼 수 있다. 보관함에는 기본 브러시 포함 64개까지 등록한다. 검토는 파일 64개, 총 128 MiB, 팁 128개까지다. [F5와 Shift+F5](brush-workflow-2026-12-28.md#큰-묶음을-나눠-변환)로 나누어 고른다.
3. [Dusk.hex](samples/Dusk.hex)를 한 파일만 놓는다. [견본](images/paletteundo-2026-12-29.png)에서 저장, 색상 사용, 마지막 추가 취소를 구분한다. 다른 형식으로 내보내면 활성 세트 하나를 즉시 기록한다. ACO RGB·ACT·GPL·JASC PAL·HEX 사이의 [색상표 제한](brush-workflow-2026-12-28.md#색상표-교환과-미리보기)을 확인한다.
4. [환경 설정 예제](samples/illustration.pprefs)와 [스킨 예제](samples/sea-glass.pskin)를 하나씩 놓고 [바뀌는 분류](images/prefsfinal-2026-12-29.png)와 [이전 색상](images/skindrop-2026-12-29.png)을 비교한다. 설정 프리셋은 화면·도구·캔버스·레이어를 다룬다. 장치 필압, 경로, 복구 정보, 키와 창 배치는 포함하지 않는다.
5. [도구 키](validation/tool-key-presets-2026-12-27.md)에서 익숙한 키를 골라 추가한 뒤 [단축키 프리셋](brush-workflow-2026-12-28.md#단축키-프리셋)에 이름을 붙여 저장한다. .pkeys를 읽을 때는 누락된 브러시를 [다시 연결](brush-workflow-2026-12-28.md#단축키의-브러시-다시-연결)한다. **초안 교체**는 파일에 빠진 키도 해제하므로 먼저 차이를 확인한다. 명시적으로 저장한 프리셋은 편집을 취소해도 남는다.

## 형식별로 남은 차이

| 출처 | 이번에 가져오는 것 | 다음 확인 |
| --- | --- | --- |
| Photoshop | [ABR v6·v10의 8비트 샘플 모양](brush-workflow-2026-12-28.md#abr-샘플-읽기), PSD RGB/8의 저장된 합성으로 팁 만들기 | ABR의 계산형 팁·이중 브러시·질감·필압은 재현하지 않는다. PSD 문서 왕복은 [별도 기준](psd-interoperability.md)을 적용한다. |
| CLIP STUDIO PAINT | 원본 ABR 또는 사용자가 만든 투명 PNG를 마스크로 사용 | SUT 직접 열기는 미지원이다. 실제 제작 앱에서 저장한 예제로 농도와 간격을 대조한다. |
| GIMP | GBR, GIH 낱개, VBR 모양, PAT 한 칸 | GIH 전환 규칙과 VBR 편집 매개변수는 유지하지 않는다. Photoshop PAT와 구별한다. |
| Krita·OpenRaster | [BUNDLE의 일부 브러시와 패턴](brush-workflow-2026-12-28.md#krita-자원-묶음), KRA·ORA에 저장된 합성 | KPP 설정, 레이어 구조와 브러시 엔진은 가져오지 않는다. |
| 이미지 | PNG·JPEG·BMP·TIFF·TGA·WebP·Netpbm 마스크와 APNG 합성 프레임, 균등 격자 분할 | 끝 모양은 최대 256px로 줄인다. 다색 원본과 애니메이션 타이밍은 유지하지 않는다. |

## 검증과 다음 순서

macOS에서 `dfcc94e`를 대상으로 아래 세 명령을 순차 실행했다. 앱 94건, 저장소 23건, 코어 2건이 통과했다. 합계 119건은 이번 최종 선별 검사 수다. [앱의 가져오기 검사](../apps/parfait/src/brushes/tips/tests.rs), [PSD 합성](../crates/parfait-storage/src/psd/reader/tests.rs), [선택 영역과 복구](../crates/parfait-storage/src/selection_layer_tests.rs), [레이어 표본](../crates/parfait-core/src/image_edit/sample.rs)을 포함한다. 앞선 작업표의 실행 수와 중복되므로 더하지 않는다. [큰 글씨](images/formatsfinal-2026-12-29.png)는 격리한 macOS 프로필에서 확인했다. 파일 선택과 드롭은 모의 입력을 포함한다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips::tests:: brushes::tips::guide:: brushes::export::tests:: shortcuts::editor::tests::compact:: shortcuts::keymap::exchange:: settings::preferences_ui::tests::compact::preference_profile settings::preferences_ui::profiles:: settings::command_picker::tests::search::preset_command_search tools::recent_colors::tests::palette:: file_opens::tests::skin_drop file_opens::tests::swatch_drop file_opens::tests::preference_file file_opens::tests::shortcut_drop --test-threads=1
cargo test --locked --offline -j 1 -p parfait-storage --lib -- abr::tests bundle:: psd::reader::tests selection_layer_tests:: --test-threads=1
cargo test --locked --offline -j 1 -p parfait-core --lib -- image_edit::sample:: clipboard_respects_selection_mask --test-threads=1
```

- [ ] 첫 실기 확인은 Finder에서 PNG 한 장을 캔버스와 보조 도구에 번갈아 놓아 그림 탭과 팁 검토를 구별한다. 배율이 다른 모니터에 팔레트를 분리한 뒤 혼합 드롭과 팝업 상태를 확인한다. Windows와 Linux에서도 같은 순서를 실행한다.
- [ ] 재배포할 수 있는 직접 제작 자료로 Photoshop·CSP·Krita·GIMP의 저장과 재열기를 확인한다. 앱 버전, 가져온 수, 가장자리 농도, 간격, 다른 설정으로 대체한 값, 실패 진단을 기록한다. 원본 보존과 개인 설정 분리를 유지한다.
- [ ] [성능 검증](performance.md)에 따라 대형 묶음 검토 중의 메모리와 취소 지연, 저장과 겹친 실제 타블렛 획의 지연을 측정한다. 이번 기능 검사로 플랫폼 간 성능이나 타사와의 동등성을 판단할 수 없다.
