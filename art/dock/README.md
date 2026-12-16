# 선착장 배경 그림

위젯 배경(`src/lib/assets/dock.png`, 240×480)의 원본이다. 그림은 미리 구워 둔 PNG 한 장이고, 앱에는 그리는 엔진이 들어가지 않는다.

- 장면: 숲 호수의 나무 선착장(TaskDock의 dock), 해 진 뒤, 등불 하나. 아래쪽은 할 일 글자가 올라가는 어두운 물.
- 도구: [pixelcore](https://github.com/xikhar/pixelcore) 0.2.0 (커밋 `d6ed15e`, MIT). `main.js`는 pixelcore의 정지 그림 시작 파일에서 출발했으므로 라이선스(`LICENSE-pixelcore`)를 함께 둔다.
- 항상 보이는 범위: 가로 30~210, 세로 0~350 점. 그 밖은 화면 배율에 따라 잘린다(`src/lib/components/Backdrop.svelte`).

## 다시 그리기

pixelcore 스킬 폴더를 `$S`라고 할 때, 저장소 밖의 빈 폴더에서:

```sh
node $S/scripts/new-project.mjs dock --kind still --size 240x480
cp <저장소>/art/dock/main.js <저장소>/art/dock/plan.json dock/ && cd dock
node $S/scripts/serve.mjs --port 8670 --detach
PX_PORT=8670 PX_GPU=swiftshader node $S/scripts/shot.mjs index.html --out dock.png --view final --t 0 --scale 1 --strict
```

개발 PC의 내장 그래픽(Intel UHD)에서는 엔진의 셰이더 하나가 링크되지 않아 소프트웨어 렌더링(`swiftshader`)으로 그렸다. 같은 입력이면 결과가 바이트까지 같다.
