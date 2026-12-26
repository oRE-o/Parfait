# 부모 폴더와 캔버스의 팔레트 색 표시 · 2026-12-27

[CLIP STUDIO PAINT의 팔레트 색상](https://help.clip-studio.com/en-us/manual_en/180_layers/Palette_color.htm)에서 부모 폴더에 직접 지정한 색의 우선순위와 맨 위 레이어의 반투명 표시를 참고했다. [Photoshop의 레이어 정리](https://helpx.adobe.com/photoshop/desktop/create-manage-layers/get-started-layers/organize-layers-in-the-layers-panel.html)처럼 이름과 색으로 레이어를 찾을 때는 직접 지정한 구분 색상을 기준으로 한다.

## 사용하기

1. 레이어 팔레트의 구분 색상 버튼이나 레이어 우클릭 메뉴에서 색을 지정한다. 여러 레이어를 함께 선택해도 된다.
2. 같은 메뉴의 **부모 폴더에 표시** 또는 **캔버스에 표시**를 켠다. **레이어 → 레이어 설정**과 단축키 설정에서도 두 명령을 사용할 수 있다. F1에서 ‘부모 폴더 색상’, ‘Folder Color’, ‘캔버스 색상’, ‘Color Overlay’로 찾을 수 있다.
3. 폴더의 **실선**은 폴더 자체의 색, **점선**은 바로 아래 자식에서 가져온 색이다. 점선에 마우스를 올리면 출처와 HEX 값을 볼 수 있다. 폴더에 직접 지정한 색을 해제하면 자식의 색이 다시 보인다. 하위 폴더의 점선은 그 위 폴더로 전파되지 않는다.
4. 캔버스 표시를 켜면 해당 색이 그림 위에 반투명하게 겹쳐진다. 레이어를 바꾼 뒤에도 하단 상태 표시줄의 색 버튼에서 출처를 확인하고 한 번 눌러 모두 끌 수 있다. 구분 색상 메뉴에서도 모두 끌 수 있다.

여러 대상에 표시를 켜면 **현재 목록에서 가장 위에 있는 색** 하나만 사용한다. 접힘과 눈 아이콘은 이 순서에 영향을 주지 않는다. 여러 레이어를 선택한 상태에서 일부만 켜져 있으면 구분 색상 메뉴에 혼합 상태로 나타난다. 한 번 누르면 가능한 모든 대상에 적용되고 다시 누르면 해제된다. 색이 없어지거나 폴더 밖으로 이동한 레이어의 표시는 잠시 사라진다. 이때 체크를 직접 해제할 수도 있다.

## 저장과 검증 범위

[표시 상태](../../apps/parfait/src/layers/parent_colors.rs)는 탭마다 레이어 ID에 연결한다. 탭을 닫으면 해제된다. 삭제한 레이어의 표시 기록은 실행 취소를 위해 각 표시 종류별로 최근에 켠 순서에 따라 최대 64개를 유지하도록 다음 설정 변경 때 정리한다. 표시를 켜거나 끄는 동작은 문서, 편집 이력, 프로젝트 및 복구 형식을 바꾸지 않는다.

[캔버스](../../apps/parfait/src/canvas.rs)에서 그림을 그린 뒤 선택 경계와 격자 전에 같은 네 꼭짓점에 표시한다. 불투명도는 48/255로 고정했다. 이미지 편집 대화상자가 떠 있는 동안에는 숨긴다. 그림의 합성 버퍼, 스포이트, 내비게이터, 내보내기에 표시 색을 섞지 않는다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- layers::parent_colors layers::tests::folder_disclosure layer_controls::palette_color layers::search static_menu_catalog eight_korean_menus parent_color cached_preferences_cover command_catalog_and_preferences nested_layer_flags status_notice:: --test-threads=1
```

[레이어 검사](../../apps/parfait/src/layers/parent_colors/tests.rs)에서 순서 변경·폴더 밖으로 이동·삭제·실행 취소·재실행과 폴더 고유 색의 우선순위를 확인한다. 같은 문서의 표시 전후 PSD 바이트를 비교한다. [레이어 검색](../../apps/parfait/src/layers/search/tests.rs)은 점선 표시를 폴더의 저장 색으로 취급하지 않는다.

[메뉴 검사](../../apps/parfait/src/menus/tests.rs)와 [상태 표시줄 검사](../../apps/parfait/src/status_notice/tests.rs)는 egui에 포인터 입력을 보내 명령을 실행한다. 회전·좌우 반전한 그림 위의 네 꼭짓점, 점선과 겹침 개수 및 버튼 전후 캔버스 경계를 960×640에서 확인한다.

macOS에서 관련 검사 21개와 Rust 형식·Git 공백 검사를 통과했다. 실제 독립 창의 작은 화면에서 메뉴 스크롤과 펜 조작은 추가 확인이 필요하다. Photoshop·CSP에서 PSD를 다시 열어 구분 색상이 호환되는지는 이번 검사의 범위에 포함되지 않는다.
