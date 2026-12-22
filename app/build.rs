use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    CxxQtBuilder::new_qml_module(QmlModule::new("org.shrippen.kaiwa").qml_files([
        "qml/Main.qml",
        "qml/ConversationPage.qml",
        "qml/StartPage.qml",
        "qml/StartCards.qml",
        "qml/StartWeek.qml",
        "qml/StartSurprise.qml",
        "qml/StartHero.qml",
        "qml/StartLanterns.qml",
        "qml/PixelSprite.qml",
        "qml/WeekChart.qml",
        "qml/PathPage.qml",
        "qml/PathLevel.qml",
        "qml/PathHouse.qml",
        "qml/PathRoad.qml",
        "qml/PathBar.qml",
        "qml/ReviewPage.qml",
        "qml/WordsPage.qml",
        "qml/ProfilePage.qml",
        "qml/SkillRows.qml",
        "qml/MistakeCharts.qml",
        "qml/SettingsPage.qml",
        "qml/SettingsSpeech.qml",
        "qml/SettingsTutor.qml",
        "qml/SettingsModels.qml",
        "qml/SettingsSync.qml",
        "qml/SettingRow.qml",
        "qml/Choice.qml",
        "qml/MainTabs.qml",
        "qml/NoticeLine.qml",
        "qml/LineNotes.qml",
        "qml/SettingsMemory.qml",
        "qml/CloseGate.qml",
        "qml/SpareLine.qml",
        "qml/SpeechMissingLine.qml",
        "qml/ConversationBar.qml",
        "qml/GoalChips.qml",
        "qml/Face.qml",
        "qml/CharacterStage.qml",
        "qml/TalkHead.qml",
        "qml/CharacterHead.qml",
        "qml/ListenAids.qml",
        "qml/LeaveDialog.qml",
        "qml/lang.js",
        "qml/leave.js",
        "qml/record.js",
    ]))
    // The pixel items are Qt Quick items.
    .qt_module("Quick")
    // Kante, copied unchanged by tools/sync-kante.sh, compiled in under qrc:/qt/qml/Kante.
    .qrc("qml/kante.qrc")
    // The images of the places (/LF119/), drawn here in Kante's colours.
    .qrc("assets/places.qrc")
    .file("src/app.rs")
    .file("src/conversation.rs")
    .file("src/hearing.rs")
    .file("src/mic.rs")
    .file("src/pixelview.rs")
    .file("src/wordbook.rs")
    .file("src/memory.rs")
    .build();
}
