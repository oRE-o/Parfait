# 이미지 복제 저장과 통합 내보내기

[CLIP STUDIO PAINT의 통합 내보내기](https://help.clip-studio.com/en-us/manual_en/210_file/Exporting_files.htm)와 [Photoshop의 BMP·Targa 옵션](https://helpx.adobe.com/photoshop/desktop/save-and-export/save-files/save-in-bmp-cineon-targa-and-raw-formats.html), [TIFF 저장](https://helpx.adobe.com/photoshop/desktop/save-and-export/save-files/save-in-tiff-format.html)을 참고했다.

파일 → 복제 저장 또는 이미지를 통합하여 내보내기에서 BMP, TIFF, Targa, WebP를 고른다. F1에서 ‘사본 저장 TIFF’, ‘export tga’ 등으로 검색할 수도 있다. 복제 저장은 파일 이름에 ‘복사본’을 붙인다. 두 경로 모두 보이는 레이어를 한 장으로 합친다. 밑그림은 기본적으로 제외하며 옵션에서 포함할 수 있다.

| 형식 | 초기 상태 | 출력 |
| --- | --- | --- |
| BMP | 흰 배경 | 비압축. 투명도를 켜면 다른 앱에서 무시될 수 있음을 안내한다. |
| TIFF | 투명도 유지 | 비압축 단일 이미지. .tif와 .tiff를 허용하고 알파 채널을 별도 표기한다. |
| Targa | 투명도 유지 | .tga, RLE 압축 |
| WebP | 투명도 유지 | 무손실 정지 이미지. 각 변은 최대 16,384 px이며 기존 문서·메모리 제한도 적용한다. |

채널당 8비트다. 투명도 유지를 끄면 흰색·검정 또는 직접 고른 배경색 위에 합성한 RGB로 저장한다. 편집 레이어를 유지하려면 Parfait 작업 파일 사본을 선택한다. CMYK·ICC 프로필 보존과 다른 앱에서의 표시 결과는 보증하지 않는다.

## 검증

macOS에서 아래 범위 19건이 통과했다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- file_exports:: static_menu_catalog defaults_cache_and_serialization toolbar_dividers_follow compact_spring_tools --test-threads=1
```

- 3×2 색상 견본을 네 형식의 RGBA와 RGB로 각각 인코딩한 뒤 디코딩한 픽셀의 순서, 반투명·완전 투명 값과 배경 합성 결과를 비교했다. TIFF ExtraSamples 값 2와 확장자 오기 차단도 확인했다.
- 비동기 복제 저장 후 원본 경로·미저장 변경·실행 취소 기록을 확인했다. 공통 출력 경로의 취소·대상 변경·메모리 부족 검사도 통과했다.
- 410×520, 글꼴 크기 24의 egui 모의 화면에서 한영 검색, 창 경계와 하단 버튼 위치, 취소를 검사했다. 실제 OS 저장 창이나 CSP·Photoshop에서의 열기는 확인하지 않았다.
- 명령 수가 256개를 넘어 내부 식별자와 정렬 기준을 넓혔다. 설정은 기존 명령 이름을 사용하며 기본 단축키 직렬화와 커맨드 바 순서를 검사했다.
