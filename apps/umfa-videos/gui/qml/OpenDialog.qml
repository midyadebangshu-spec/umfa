import QtQuick.Dialogs

// Loaded only when asked for, so that the rest works without the dialog module
FileDialog {
    property bool forSubtitles: false
    title: forSubtitles ? "Add a subtitle file" : "Open a video"
    nameFilters: forSubtitles
        ? ["Subtitles (*.srt *.ass *.ssa *.vtt *.sub)", "All files (*)"]
        : ["Video and music (*.mp4 *.m4v *.mkv *.webm *.avi *.mov *.wmv *.flv *.mpg *.mpeg *.ts *.3gp *.ogv *.mp3 *.m4a *.flac *.ogg *.opus *.wav)", "All files (*)"]
    onAccepted: window.load(selectedFile.toString())
}
