# 외부 브러시와 익숙한 작업 환경

2026년 12월 28일 14시 39분부터 29일 2시 39분까지 한국 시간 기준. [이전 인계](continuous-improvement-handoff-2026-12-28.md)와 최종 병합 `37164d2`에서 이어 간다.

## 작업표

- [x] [ABR 샘플 읽기](#abr-샘플-읽기). 리소스 상한, 손상 입력과 PSD 회귀 확인.
- [x] [브러시 끝 가져오기](#브러시-끝-가져오기). 선택 창·끌어놓기·이름 충돌·분류·저장 후 재실행 확인.
- [x] [GBR과 이미지 팁](#gbr과-이미지-팁) 가져오기와 파일별 지원 범위 확인.
- [ ] 실제 교환 경로를 늘린다. 독립적으로 만든 팁으로 획과 반투명 테두리를 검증하고, ABR 이전 형식이나 공개된 다른 로컬 브러시 형식의 지원 범위를 넓힌다. 미지원 SUT·계산형 등의 안내도 확인한다.
- [ ] 사용자가 가져온 브러시를 곧바로 찾고 시험하고 관리하도록 한다. 많은 팁, 비슷한 이름, 긴 이름, 남은 자리와 실패 원인에 주의한다.
- [ ] 단축키 설정에서 충돌하는 기존 명령을 보고 변경·취소·복원하는 비용을 줄인다. 기존 [도구 키 묶음](validation/tool-key-presets-2026-12-27.md)과 .pkeys 교환부터 대조한다.
- [ ] 키 배치에 사용자가 이름을 붙여 여러 개를 로컬에 저장하고 전환한다. 누락된 브러시나 중복 이름으로 다른 명령에 잘못 연결되지 않게 한다.
- [ ] 자주 바꾸는 환경 설정을 이름 있는 프리셋으로 묶는다. 적용 범위와 달라질 항목을 보여 주고 취소·복원과 재시작을 확인한다. 최근 파일·복구 정보·문서 경로는 제외한다.
- [ ] 좁은 팔레트와 큰 글꼴, 현대 스킨과 클래식의 대비, 한영 검색, 아이콘과 키보드 탐색을 실행 화면에서 점검한다. 이후는 실제 불편과 미구현 기능을 우선한다.
- [ ] 마감 시 검증한 범위와 외부 앱·실기에서 남은 확인을 나눠 인계하고 원격 상태를 대조한다.

## ABR 샘플 읽기

[저장소 모듈](../crates/parfait-storage/src/abr.rs)에서 v6·v10 하위 버전 1·2의 8비트 샘플을 읽는다. 원시 행과 PackBits 압축 행을 지원한다. 사각형 마스크는 가로세로 비율을 유지하도록 가운데를 맞추고 빈 공간을 투명하게 채운다. 큰 팁은 최대 256×256으로 줄인다. 파일 64 MiB, 팁 128개, 원본 한 변 8192px, 전체 64 Mi 픽셀로 제한한다. 전체 해상도의 픽셀 버퍼를 만들지 않는다.

직접 구성한 [행·다중 팁·잘린 파일 검사](../crates/parfait-storage/src/abr/tests.rs)와 공유한 [PackBits](../crates/parfait-storage/src/packbits.rs)의 PSD 읽기 회귀를 macOS에서 확인했다. `cargo test --offline --locked -j 1 -p parfait-storage --lib -- abr::tests psd::reader::tests --test-threads=1` 9건 통과. 상용 앱에서 저장한 파일은 별도 검증이 남았다.

## 브러시 끝 가져오기

[Photoshop에서 선택한 브러시를 내보내는 방법](https://experienceleague.adobe.com/en/docs/substance-3d-painter/using/painting/presets/photoshop-brush-presets/exporting-brush-presets-from-photoshop)과 [CLIP STUDIO PAINT에서 보조 도구를 가져오는 방법](https://help.clip-studio.com/en-us/manual_en/150_tools/Importing_tools.htm)을 비교했다. 사용 권한이 있는 로컬 파일만 선택한다.

Parfait에서 **보조 도구 → 더보기 → 브러시 끝·프리셋 가져오기**로 ABR 하나를 고르거나 창에 놓는다. [선택 창](../apps/parfait/src/brushes/tips/review.rs)에서 모양과 등록 분류를 고르고 추가한다. 팁이 하나면 미리 선택한다. 여러 개면 직접 고르거나 남은 자리만큼 한 번에 고른다. 현재 라이브러리 한도는 64개다. 파일 이름과 팁 순번으로 이름을 만들며 같은 이름이면 번호를 더한다.

가져오는 범위는 **브러시 끝의 불투명도 모양**이다. 필압과 간격에는 Parfait 기본값을 사용한다. 원본 프리셋 이름, 계산형 브러시, 16비트 팁, 질감, 이중 브러시와 동작 설정은 재현하지 않는다. 서로 다른 설정에서 같은 끝 모양을 공유하는 경우 원본 브러시 개수와 보이는 팁 수가 다를 수 있다.

[앱 검사](../apps/parfait/src/brushes/tips/tests.rs)는 macOS 410×520pt, 24pt 글꼴을 모의 입력으로 확인했다. 대문자 확장자, 혼합 드롭 거부, 다른 편집 창 보호, 취소, 두 번째 팁만 ‘이동’에 등록, 다시 열어 기존 키와 팁 픽셀 확인, 이름 중복과 저장 실패 시 복원을 포함한다. 가져올 때 작업 중인 그림과 선택한 색은 그대로 유지했다. 아래 검사 7건 통과.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips::tests brushes::naming::tests manage_menu_keeps dropped_files_validate --test-threads=1
```

[실제 가져오기 창](images/abr-tips-2026-12-28.png)은 별도 캐시 프로필에서 직접 만든 96×96px 팁 여덟 개로 확인했다. `--preview-abr <파일> --screenshot-once <경로>`로 열어 네 열의 모양과 분류, 미선택 시 비활성 상태를 확인했다. 저장을 누르지 않고 정상 종료했다.

## GBR과 이미지 팁

[형식별 읽기](../apps/parfait/src/brushes/tips/formats.rs)와 [선택 창](../apps/parfait/src/brushes/tips/review.rs)을 연결했다. 보조 도구 메뉴에서 파일 하나를 선택하면 모양과 추가할 분류를 미리 볼 수 있다. 일반 이미지 파일을 작업 창에 놓으면 기존처럼 그림을 연다.

| 파일 | 가져올 수 있는 내용 | 확인할 제한 |
| --- | --- | --- |
| [GIMP GBR](https://developer.gimp.org/core/standards/gbr/) | v1·v2 회색조 값 또는 RGBA 알파와 유효한 UTF-8 이름. v2의 폭 기준 간격은 여백을 포함한 지름 기준으로 바꾼다. | 원본 RGB는 저장하지 않는다. v1은 기본 간격을 쓴다. 적용 가능한 범위는 1~1000%다. 단독 드롭도 지원한다. |
| PNG·JPEG·BMP·TIFF·TGA·WebP | 투명한 곳이 있으면 알파를 사용한다. 불투명한 그림은 어두운 부분이 진하게 찍힌다. 직사각형은 투명한 여백으로 비율을 유지한다. | 빈 팁, 다중 페이지·레이어 TIFF, 애니메이션 WebP는 제외한다. 여러 이미지를 함께 선택하면 기존처럼 직접 등록한다. |

GBR과 이미지 팁은 파일당 최대 16 MiB, 한 변 최대 8192px다. TIFF에는 그림 가져오기와 동일한 추가 제한이 있다. 등록한 끝 모양은 최대 256×256으로 저장한다. 브러시 크기와 색은 등록 후 바꿀 수 있다.

macOS에서 [관련 검사](../apps/parfait/src/brushes/tips/tests.rs) 6건 통과. 직접 구성한 GBR v2의 회색조·RGBA, 한글 이름, 23% 간격, 잘못된 서명과 헤더, 여섯 이미지 형식에서 가로세로 비율과 알파·빈 팁, 기존 ABR 드롭과 등록을 검사했다. v1과 외부 앱에서 내보낸 실제 파일은 추가 확인이 필요하다.

```sh
cargo test --config profile.test.package.parfait.opt-level=0 --locked --offline -j 1 -p parfait --bin parfait -- brushes::tips:: manage_menu_keeps dropped_files_validate --test-threads=1
```
