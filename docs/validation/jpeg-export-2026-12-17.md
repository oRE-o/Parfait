# JPEG 통합 내보내기 — 2026-12-17

CSP의 공개 [파일 내보내기 안내](https://help.clip-studio.com/en-us/manual_en/210_file/Exporting_files.htm)에서 JPEG 품질 조정을, [투명 배경 안내](https://support.clip-studio.com/en-us/faq/articles/20190083)에서 JPEG의 투명도 미지원을 확인했다. 독점 코드/자산 없이 기존 로컬 이미지 encoder와 Parfait 출력 경로를 사용한다.

## 동작

- 파일 → 이미지를 통합하여 내보내기 → JPEG를 실제 명령/사용자 단축키·명령 선택기에 연결한다. 기존 명령 식별자는 유지하고 새 명령만 뒤에 추가한다.
- RGB 8비트, 원본 픽셀 크기, 품질 1~100(기본 90)과 투명 영역 배경색(기본 흰색/검정/직접 선택), 밑그림 포함 여부를 고른다. 표시된 레이어·마스크·불투명도를 기존 출력 합성기로 통합하고 선택 범위로 자르지 않는다. 밑그림은 기본 제외한다.
- 투명 픽셀을 검정으로 단순 버리지 않고 straight RGBA와 배경색을 반올림 합성한다. 같은 Vec 안에서 RGB로 압축해 두 번째 전체 RGB 버퍼를 만들지 않는다. PNG의 투명도/PSD 레이어 경로는 그대로다.
- 기존 단일 내보내기 worker·메모리 사전 예약·취소·임시 파일/fsync·대상 변경 검사/원자적 확정에 연결한다. 출력 도중 그림 입력을 막지 않고 원본 파일 연결·저장 상태·Undo/Redo를 바꾸지 않는다. `.jpg`/`.jpeg`는 대소문자를 구분하지 않고, 다른 확장자·열린 원본 대상은 거부한다. 메모리 부족은 Undo를 정리하지 않고 거부한다.
- 품질 조절은 손실 압축의 설정이며 이번 창에는 압축 결과 미리보기가 없다. DPI/ICC/CMYK·출력 크기 변경·JPEG 원본 덮어쓰기/편집 파일 저장을 구현한 것으로 세지 않는다.

## 검증

M1 MacBook Air/macOS 15.7.5/Rust 1.99.1에서 `ondo run .../cargo-run test --offline --locked -j 1 -p parfait --bin parfait -- file_exports:: --test-threads=1`를 실행했다. 여섯 대상 검사가 1분 03초 빌드/0.35초에 통과했다. 새 독립 matte 표본은 모든 alpha 값·세 배경색의 반올림, 실제 JPEG decode·품질별 크기 차이·밑그림 포함/제외·취소·비변경을 확인했다. 비동기 파일 표본은 기존 파일 교체·반투명 색·대상/확장자·예산 거부·Undo/Redo 보존을 확인했다. 기존 PNG/원자적 실패·취소/대상 변경·PSD와 새 JPEG 설정 창 Escape 검사도 포함한다. 전체 앱 suite는 반복하지 않았다.

첫 Clippy는 새 테스트 fixture의 고정 길이 `chunks_exact` 표기만 지적했다. 이를 `as_chunks`로 바꾼 최종 app all-target Clippy가 5.46초에 통과했다. 전체 fmt/diff check와 native 빌드(40.08초)도 통과했다. 코어 합성기는 바꾸지 않았으며 JPEG의 손실 픽셀을 PNG와 같다고 주장하지 않는다. 최종 QA 실행 파일 SHA-256은 `6bbdec8d41f0cd72a966ff2a23112adb436dae17c1b0f66f069a99d6b7503628`이다.

`ondo wait` 후 최종 macOS QA 앱에서 파일 → 이미지를 통합하여 내보내기 → JPEG를 열고 설정 배치를 실제 화면으로 확인했다. 품질 숫자 75·검정 배경을 고른 뒤 저장 위치 창을 취소해도 설정이 남았다. 다시 저장 위치를 열어 자체 연구 폴더에 새 `round40-native-export.jpg`를 생성했고 완료 알림을 확인했다. Pillow에서 별도로 JPEG/RGB/128×96·1,057바이트를 재해석했다. 투명 모서리는 `(0,0,0)`, 채색 표본은 `(192,95,79)`, 투명 구멍 표본은 손실 압축 영향으로 `(1,0,0)`이었다. 출력 SHA-256은 `cf6884ba7d70ba27316621d63d7223e537c194e7062e2a488eda280210999780`이다. 시험 파일은 저장소 밖 자체 QA 산출물이다.

기존 네 탭·128×96 원본·두 레이어·선택·빈 Undo/Redo와 저장 필요 상태는 유지됐다. preferences 전체 JSON은 시험 전 v42 baseline과 정확히 같았고, native 로그의 기존 panic 1건은 늘지 않았다. QA 앱은 최종 빌드로 열어 두었다. Windows/Linux·물리 타블렛·Photoshop/CSP 본체와 ICC 교환은 이번 검사로 증명하지 않는다. 다른 고부하 작업/온도 대기 동안 같은 세션을 유지하며 중복 작업이나 다른 앱 종료를 실행하지 않았다.
