# 배경 그림

위젯 배경(`src/lib/assets/backdrops/*.png`, 각 240×480)의 원본이다. 그림은 미리 구워 둔 PNG이고, 앱에는 그리는 엔진이 들어가지 않는다.

| 그림 | 원본 | 장면 |
| --- | --- | --- |
| `dock.png` | `dock.js` | 숲 호수의 나무 선착장(TaskDock의 dock), 등불, 초승달 |
| `cabin.png` | `cabin.js` + `common.js` | 눈 덮인 산장, 오로라, 설산 |
| `lighthouse.png` | `lighthouse.js` + `common.js` | 노을 바다의 등대와 돛단배 |
| `city.png` | `city.js` + `common.js` | 밤 도시 옥상, 보름달 앞의 고양이, 물탱크 |

- 네 장 모두 위쪽 106줄이 풍경이고, 그 아래는 할 일 글자가 올라가는 어둡고 잔잔한 면(물·눈밭·벽돌)이다.
- 항상 보이는 범위: 가로 30~210, 세로 0~350 점. 그 밖은 화면 배율에 따라 잘린다(`src/lib/components/Backdrop.svelte`).
- 도구: [pixelcore](https://github.com/xikhar/pixelcore) 0.2.0 (커밋 `d6ed15e`, MIT). pixelcore의 정지 그림 시작 파일에서 출발했으므로 라이선스(`LICENSE-pixelcore`)를 함께 둔다.

## 다시 그리기

pixelcore 스킬 폴더를 `$S`라고 할 때, 저장소 밖의 빈 폴더에서:

```sh
node $S/scripts/new-project.mjs art --kind still --size 240x480
cp <저장소>/art/backdrops/*.js <저장소>/art/backdrops/plan.json art/ && cd art
for n in dock cabin lighthouse city; do sed "s/main\.js/$n.js/" index.html > $n.html; done
node $S/scripts/serve.mjs --port 8670 --detach
PX_PORT=8670 PX_GPU=swiftshader node $S/scripts/shot.mjs cabin.html --out cabin.png --view final --t 0 --scale 1 --strict
```

한 장에 30초~1분쯤 걸린다. 동시에 여러 장을 돌리면 시간 초과로 실패할 수 있으니 하나씩 한다.
개발 PC의 내장 그래픽(Intel UHD)에서는 엔진의 셰이더 하나가 링크되지 않아 소프트웨어 렌더링(`swiftshader`)으로 그렸다.

## 배경 더하기

그림을 `src/lib/assets/backdrops/`에 넣고, `src/lib/backdrops.svelte.ts`에 색과 함께 한 줄, `src/lib/strings.ts`의 `backdrop.names`에 이름을 더한다.
