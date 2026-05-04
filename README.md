# 사용법
## 1. CurseForge API 키 추가
추가 안해도  쓸 수 있지만 CurseForge에서 제공하는 모드도 다운받을 수 있으려면 아래와 같이 키를 제공해야 한다:
```sh
CURSEFORGE_API = "..." cargo run
```

## 2. 빌드된 모드가 들어있는 폴더 설정
빌드된 모드는 기본적으로 "./built"로 설정된다. 이를 바꾸려면 아래와 같이 쓴다:
```
cargo run -- --built ./some/other/path
```
