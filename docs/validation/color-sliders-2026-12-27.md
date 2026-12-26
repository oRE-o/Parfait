# 컬러 슬라이더 · 2026-12-27

[CLIP STUDIO PAINT 컬러 슬라이더](https://help.clip-studio.com/en-us/manual_en/300_color/Color_Slider_palette.htm)의 색상 모델 선택과 숫자 입력, [Photoshop 색상 패널](https://helpx.adobe.com/photoshop/desktop/adjust-color/choose-colors/choose-colors-in-the-color-panel.html)의 전경색·배경색 선택 방식을 참고했다.

## 두 색을 함께 조정하기

1. **창 → 컬러 슬라이더**를 연다. F1이나 단축키 설정에서는 ‘색상 패널’, ‘color panel’, ‘HSB’, ‘HLS’로도 찾을 수 있다. 투명색 사용 중에는 마지막으로 앞에 둔 색이 선택된다.
2. 메인과 서브 중 하나를 누르고 RGB, HSV, HSL 탭에서 조절한다. 색상 띠를 끌거나 오른쪽 수치를 클릭해 직접 입력한다. 띠에 포커스가 있으면 방향키로 1씩, Shift와 함께 10씩 바꾸고 Home과 End로 양 끝을 선택한다. 회색이나 검은색에서 먼저 색상 각도를 정한 다음 채도와 명도를 올릴 수 있다.
3. 두 색을 오가면서 **원래 색**과 **새 색**을 비교한다. 원래 색을 누르거나 **복원**을 선택하면 현재 칸만 되돌린다. HEX는 #을 생략해도 된다. 잘못된 값이 남은 칸에는 느낌표가 뜨고 두 색 모두 확정할 수 없다.
4. **둘 다 적용**을 누르거나 색상 띠에서 Enter를 누르면 두 색이 함께 저장되고 선택한 칸이 그리기 색이 된다. 숫자나 HEX를 입력할 때 첫 Enter는 입력만 마친다. 취소·Esc·창 닫기는 두 색과 투명색 선택 상태를 그대로 둔다.

## 검사

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- color_settings:: tools::color_readout static_menu_catalog numeric_tracks_use cached_preferences_cover eight_korean_menus --test-threads=1
```

macOS에서 관련 검사 11개와 Rust 형식, Git 공백 검사를 통과했다. 화면 배치는 egui 좌표로 검사했다.

[슬라이더 검사](../../apps/parfait/src/color_settings/sliders/tests.rs)는 RGB·HSV·HSL 왕복, 색상 띠의 기준점, 검정·흰색을 거친 HSL 채도 보존을 확인한다. 960×640 전체 UI에 포인터와 키 입력을 전달해 한 프레임 안에 드래그와 해제를 마치는 동작, 숫자 입력, 탭과 대상 변경, 복원, HEX 오류, 취소와 확정, 그림·실행 취소 기록·최근 색 유지, 설정 재열기를 확인한다. 346×510 화면과 글꼴 24에서는 세 탭의 색상 띠·숫자·하단 버튼 경계를 검사한다.

[편집 창](../../apps/parfait/src/color_settings/sliders.rs)은 세 가지 RGB 기반 표현을 제공한다. 설정 버전 47과 기존 색상 저장 방식을 유지하며 편집 중인 임시 값은 저장하지 않는다. 별도 도킹, CMYK와 ICC 프로필 변환, 실제 타블렛과 Windows·Linux 화면 검증은 남아 있다.
