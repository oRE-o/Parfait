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

## 다시 열기와 레이어로 가져오기

[CLIP STUDIO PAINT의 캔버스에 이미지 가져오기](https://help.clip-studio.com/en-us/manual_en/210_file/Import_image_file_to_canvas.htm)와 [Photoshop의 WebP 열기·드롭](https://helpx.adobe.com/photoshop/desktop/save-and-export/save-files/save-and-open-webp-files-in-photoshop.html)을 참고했다.

- 파일 → 그림 열기, 파일 드롭, 최근 파일, 파일 → 가져오기에서 BMP·TIFF(.tif/.tiff)·Targa(.tga)·WebP를 읽는다. F1에서 ‘WebP 열기’, ‘import tga’, ‘레이어로 가져오기’로 찾을 수 있다.
- 새 탭은 원본 파일과 연결되지 않는다. 레이어로 가져오면 활성 레이어 위에 일반 픽셀 레이어를 가운데 정렬하고 한 번에 실행 취소할 수 있다.
- 로컬 파일 32 MiB, 각 변 1~4096 px, 디코딩 출력 128 MiB 제한과 기존 단일 작업 대기열을 유지한다. 압축 전후 크기가 달라서 내보낸 파일도 32 MiB를 넘으면 다시 열지 못한다.
- 한 페이지 RGB·회색조 TIFF를 지원한다. 미리 곱한 알파를 복원하고 방향을 적용하며 16비트 값은 8비트로 변환한다. 여러 페이지, ImageSourceData가 있는 TIFF, 애니메이션 WebP는 정지 이미지 저장 방법을 안내한다. 색상표 Targa, CMYK 및 ICC 색 관리, 연결 소재와 스마트 오브젝트 편집은 지원 범위에서 제외한다.

macOS에서 아래 26건이 통과했다. 2×2 반투명 견본을 네 형식 모두 비동기로 저장한 뒤 다시 열고 레이어 삽입·실행 취소와 원본 바이트를 대조했다. 300×360 egui 모의 화면에서 드롭 안내의 경계, WebP 드롭과 최근 파일 재열기를 확인했다. 잘못된 RLE 길이, WebP 메타데이터 길이와 애니메이션 표시, 다중 페이지 TIFF, 네 형식의 폭 초과도 검사했다. 실제 파일 선택 창과 외부 앱 사이의 왕복 검증은 남아 있다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- file_opens:: image_import:: recent_files:: file_exports::copy_tests:: file_exports::flat:: --test-threads=1
```

## 큰 이미지의 레이어 배치

[Photoshop의 파일 배치](https://helpx.adobe.com/photoshop/desktop/create-open-import-images/import-files/place-a-file-in-photoshop.html)와 [CLIP STUDIO PAINT의 이미지 가져오기](https://help.clip-studio.com/en-us/manual_en/210_file/Import_image_file_to_canvas.htm)를 참고했다.

파일 → 가져오기 → 이미지를 레이어로…에서 한 변이라도 캔버스를 넘는 경우에만 배치 창을 연다. 기존 크기가 맞으면 그대로 삽입한다. 입력 파일 크기와 해상도 제한은 유지한다.

- 바둑판 위의 축소판으로 캔버스 안에서 차지할 위치와 여백을 보여 준다. 배치 전후 픽셀 크기를 표기한다. 축소판은 위치 확인용이며 보간 결과의 픽셀 단위 미리보기는 제공하지 않는다.
- ‘부드럽게’는 각 픽셀이 덮는 면적과 투명도에 따라 색을 섞는다. ‘픽셀 아트’는 원본에서 가장 가까운 픽셀을 고른다. Ctrl/Cmd+Enter로 배치하며 Esc로 취소한다. 원본 크기를 유지하려면 새 탭을 고른다.
- 디코딩한 픽셀을 보관하므로 대기 중 원본 파일이 바뀌어도 다시 읽지 않는다. 작업자가 축소를 마친 뒤 대상 탭과 편집 상태를 재검사한다. 원본 경로와 캔버스 크기는 바뀌지 않는다. 임의 위치 이동이나 회전은 배치 후 변형 도구를 사용한다.

```sh
cargo test --locked --offline -j 1 -p parfait --bin parfait -- file_opens:: image_import:: flat_exports_open_with_alpha --test-threads=1
```

macOS에서 관련 검사 21건을 통과했다. egui 모의 화면 410×520에서 글꼴 크기 24와 창·버튼 경계, 단축키로 16×8을 8×4로 배치하는 동작과 위아래 여백, 원본 변경 후 배치, 실행 취소·다시 실행을 확인했다. Esc로 취소한 후 메모리 예약과 다시 실행 기록도 확인했다. 별도 포인터 입력으로 5×17 원본을 새 탭에 열어 픽셀과 이전 그림을 대조했다. 투명한 빨강과 불투명한 파랑을 섞을 때 붉은 테두리가 생기지 않는지와 홀수 배율의 영역 평균도 검사했다.
