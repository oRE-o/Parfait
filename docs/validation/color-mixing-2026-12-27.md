# 색 혼합 팔레트 · 2026-12-27

[CLIP STUDIO PAINT의 색 혼합 팔레트](https://help.clip-studio.com/en-us/manual_en/300_color/Color_Mixing_palette.htm)에서 별도의 혼합판, 붓과 섞기 전환, 자주 쓰는 색, 크기 선택과 판 전용 취소·재실행을 참고했다. [Photoshop의 혼합 브러시](https://helpx.adobe.com/photoshop/desktop/apply-painting-techniques/create-fill-with-patterns/paint-with-mixer-brush.html)에서 붓이 밑색을 묻혀 오는 동작과 Option/Alt로 색을 추출하는 방법을 참고했다.

## 사용하기

1. **창 → 색 혼합 팔레트**를 연다. F1이나 단축키 설정에서 ‘혼색’, ‘조색’, ‘Mixer Brush’, ‘Color Mixing’으로도 찾을 수 있다.
2. 오른쪽 메인·서브와 기본색, 고정 견본, 최근 색에서 고르면 붓으로 전환한다. **붓(B)**으로 두 색을 칠하고 **섞기(M)**로 경계를 가로질러 끈다. 크기는 소·중·대나 4~96px 범위에서 지정한다.
3. **스포이트(I)** 또는 **Option/Alt를 누른 채 클릭**으로 판에서 원하는 색을 얻는다. 드래그하면 아래 견본과 HEX가 바뀐다. **지우개(E)**로 일부를 지우거나 **비우기**로 전체를 지울 수 있다.
4. **Cmd/Ctrl+Z**는 판의 마지막 획이나 비우기를 취소한다. **Cmd/Ctrl+Shift+Z** 또는 **Cmd/Ctrl+Y**로 다시 실행한다. 캔버스의 실행 취소 기록과는 독립적이다.
5. 하단에서 적용 대상을 메인 또는 서브로 지정하고 **색상 적용**이나 **Cmd/Ctrl+Enter**로 확정한다. 적용한 혼합판은 앱을 종료할 때까지 다시 열 수 있다. 취소·Esc·창 닫기는 열기 전 색과 혼합판을 보존한다. 최근 색은 실제로 그림에 사용한 경우에만 갱신한다.

## 저장 범위와 비용

[혼합판](../../apps/parfait/src/tools/recent_colors/mixing/sheet.rs)은 288×192 RGB 픽셀에 섞기 붓의 안쪽 표본을 이동 거리에 맞춰 혼합한다. 획마다 첫 픽셀 변경 시 한 번만 원본을 복사한다. 실행 취소와 다시 실행을 합쳐 최대 12장, 편집본과 마지막 확정본을 합쳐 최대 14장의 RGB 데이터가 필요하다. 이 데이터의 상한은 2,322,432바이트다. 텍스처와 전송용 버퍼, UI 비용은 별도다. [편집 창](../../apps/parfait/src/tools/recent_colors/mixing.rs)은 처음 표시할 때와 전체 복원 시 전체 이미지를 보내고 그 외에는 변경 영역을 감싸는 사각형만 갱신한다.

문서·자동 저장·환경설정 형식을 변경하지 않았다. 창을 닫으면 혼합판의 실행 취소 기록이 사라진다. 독립 도킹, 확대·축소, 캔버스에서 직접 색 추출, 재시작 후 혼합판 복원, 물리 펜과 Windows·Linux 화면 검증은 남아 있다.

## 검사

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- tools::recent_colors color_settings:: tools::color_readout static_menu_catalog numeric_tracks_use cached_preferences_cover eight_korean_menus --test-threads=1
```

[혼합 계산 검사](../../apps/parfait/src/tools/recent_colors/mixing/sheet.rs)는 같은 직선을 단일 이동과 여러 입력으로 그린 결과, 부분 갱신과 전체 이미지의 픽셀 일치, 12단계 제한과 변화 없는 획의 재실행 보존을 확인한다. [UI 검사](../../apps/parfait/src/tools/recent_colors/tests/mixing.rs)는 960×640 전체 UI의 포인터와 키 입력, 취소와 재열기, 두 대상에 적용, 그림·실행 취소 기록·견본 보존을 다룬다. 글꼴 24로 960×512, 410×520, 960×640에서 혼합판과 적용 대상, 하단 버튼 경계를 비교한다.

macOS에서 관련 검사 25개, Rust 형식 및 Git 공백 검사를 통과했다. 화면 배치와 입력은 egui에서 검사했다.
