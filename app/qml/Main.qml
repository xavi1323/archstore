import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import org.archstore.desktop 1.0

Kirigami.ApplicationWindow {
    id: root

    width: 1180
    height: 780
    minimumWidth: 760
    minimumHeight: 560
    visible: true
    title: qsTr("ArchStore")

    globalDrawer: Kirigami.GlobalDrawer {
        title: qsTr("ArchStore")
        titleIcon: "applications-other"

        actions: [
            Kirigami.Action {
                text: qsTr("Discover")
                icon.name: "search"
                checked: true
            },
            Kirigami.Action {
                text: qsTr("Installed")
                icon.name: "view-list-details"
                enabled: false
            },
            Kirigami.Action {
                text: qsTr("Updates")
                icon.name: "system-software-update"
                enabled: false
            }
        ]
    }

    pageStack.initialPage: Kirigami.Page {
        id: discoverPage
        title: qsTr("Discover")

        ArchStoreBackend {
            id: backend
            status: qsTr("Ready. Search and source integration are being built.")
        }

        ColumnLayout {
            anchors.fill: parent
            spacing: Kirigami.Units.largeSpacing

            Kirigami.Heading {
                Layout.fillWidth: true
                level: 1
                text: qsTr("Discover software")
            }

            Label {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                opacity: 0.72
                text: qsTr("Browse applications from Arch repositories, the AUR, Flatpak, and AppImage.")
            }

            RowLayout {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                TextField {
                    id: searchField
                    Layout.fillWidth: true
                    placeholderText: qsTr("Search applications…")
                    focus: true
                    onAccepted: backend.submitSearch(text)
                }

                Button {
                    text: qsTr("Search")
                    icon.name: "search"
                    onClicked: backend.submitSearch(searchField.text)
                }
            }

            Flow {
                Layout.fillWidth: true
                spacing: Kirigami.Units.smallSpacing

                Repeater {
                    model: ["Arch", "AUR", "Flatpak", "AppImage"]
                    delegate: Rectangle {
                        required property string modelData
                        radius: height / 2
                        height: sourceLabel.implicitHeight + Kirigami.Units.smallSpacing * 2
                        width: sourceLabel.implicitWidth + Kirigami.Units.largeSpacing
                        color: Qt.rgba(0.45, 0.55, 0.72, 0.14)

                        Label {
                            id: sourceLabel
                            anchors.centerIn: parent
                            text: modelData
                        }
                    }
                }
            }

            Label {
                Layout.fillWidth: true
                wrapMode: Text.WordWrap
                opacity: 0.72
                text: backend.status
            }

            ScrollView {
                Layout.fillWidth: true
                Layout.fillHeight: true
                clip: true

                TextArea {
                    text: backend.results
                    readOnly: true
                    wrapMode: TextEdit.Wrap
                    background: null
                    font.family: "monospace"
                    placeholderText: qsTr("Search results will appear here.")
                }
            }
        }
    }
}
