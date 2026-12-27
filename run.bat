@echo off

rem Persistent and data files are loaded relative to the working directory.
cd /d "%~dp0"

rem Mirror Akivili's Config, ExcelOutput, and ExcelOutputGameCore paths for updates.
if not defined HOYO_GAME_DATA_DIR (
    for %%I in ("%~dp0resources") do set "HOYO_GAME_DATA_DIR=%%~fI"
)

if not exist "%HOYO_GAME_DATA_DIR%\ExcelOutput" (
    echo Game data not found. Set HOYO_GAME_DATA_DIR to the Akivili output directory.
    exit /b 1
)
if not exist "%HOYO_GAME_DATA_DIR%\Config\LevelOutput\RuntimeFloor" (
    echo RuntimeFloor data not found under "%HOYO_GAME_DATA_DIR%".
    exit /b 1
)
if not exist "%HOYO_GAME_DATA_DIR%\ExcelOutputGameCore\StageConfig.json" (
    echo StageConfig.json not found under "%HOYO_GAME_DATA_DIR%\ExcelOutputGameCore".
    exit /b 1
)
if not exist "%HOYO_GAME_DATA_DIR%\ExcelOutputGameCore\AvatarConfig.json" (
    echo AvatarConfig.json not found under "%HOYO_GAME_DATA_DIR%\ExcelOutputGameCore".
    exit /b 1
)
if not exist "%HOYO_GAME_DATA_DIR%\ExcelOutput\ActivityConfig.json" (
    echo ActivityConfig.json not found under "%HOYO_GAME_DATA_DIR%\ExcelOutput".
    exit /b 1
)
if not exist "%HOYO_GAME_DATA_DIR%\ExcelOutput\ChallengeBossMazeConfig.json" (
    echo ChallengeBossMazeConfig.json not found under "%HOYO_GAME_DATA_DIR%\ExcelOutput".
    exit /b 1
)
if not exist "%HOYO_GAME_DATA_DIR%\ExcelOutput\CocoonConfig.json" (
    echo CocoonConfig.json not found under "%HOYO_GAME_DATA_DIR%\ExcelOutput".
    exit /b 1
)

start cmd /k cargo run --bin gameserver

start cmd /k cargo run --bin sdkserver
