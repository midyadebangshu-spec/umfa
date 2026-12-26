// The player as a remote control sees it (MPRIS, on D-Bus): media keys, the
// desktop's media controls and the like. Qt can only answer D-Bus from C++, so
// this file does the talking and nothing else: src/ says what is playing and
// does what is asked. Everything here runs on the program's main thread.

#include <QtCore/QCoreApplication>
#include <QtCore/QElapsedTimer>
#include <QtCore/QQueue>
#include <QtDBus/QDBusConnection>
#include <QtDBus/QDBusMessage>
#include <QtDBus/QDBusObjectPath>
#include <QtDBus/QDBusVariant>
#include <QtDBus/QDBusVirtualObject>
#include <QtGui/QGuiApplication>
#include <QtGui/QWindow>

// What src/backend.rs tells; the two must match
struct Now {
    int status; // 0 stopped, 1 playing, 2 paused
    const char *title;
    const char *artist;
    const char *url;
    unsigned track; // 0 when nothing is open
    double position;
    double duration;
    double rate;
    double volume; // 0 to 1
    bool next;
    bool previous;
};

namespace {

const QString PATH = QStringLiteral("/org/mpris/MediaPlayer2");
const QString ROOT = QStringLiteral("org.mpris.MediaPlayer2");
const QString PLAYER = QStringLiteral("org.mpris.MediaPlayer2.Player");
const QString PROPERTIES = QStringLiteral("org.freedesktop.DBus.Properties");

// What can be asked; the numbers must match src/backend.rs
enum Ask { Nothing, Play, Pause, PlayPause, Stop, Next, Previous, SeekBy, SeekTo, Volume, Rate };
struct Asked {
    int what;
    double value;
    unsigned track;
};

QString trackPath(unsigned track)
{
    return track ? QStringLiteral("/org/umfa/videos/track/%1").arg(track)
                 : QStringLiteral("/org/mpris/MediaPlayer2/TrackList/NoTrack");
}

class Mpris : public QDBusVirtualObject
{
public:
    QQueue<Asked> asked;

    void show(const Now &now)
    {
        const unsigned before = m_track;
        const double expected = m_position + (m_status == 1 && m_clock.isValid() ? m_clock.elapsed() / 1000.0 * m_rate : 0);
        const QVariantMap old = player();
        m_status = now.status;
        m_track = now.track;
        m_title = QString::fromUtf8(now.title);
        m_artist = QString::fromUtf8(now.artist);
        m_url = QString::fromUtf8(now.url);
        m_position = now.position;
        m_duration = now.duration;
        m_rate = now.rate;
        m_volume = now.volume;
        m_next = now.next;
        m_previous = now.previous;
        m_clock.restart();

        // Only what is new is announced; where the film has got to is asked for
        QVariantMap changed;
        const QVariantMap all = player();
        for (auto it = all.begin(); it != all.end(); ++it)
            if (it.key() != QLatin1String("Position") && old.value(it.key()) != it.value())
                changed.insert(it.key(), it.value());
        if (!changed.isEmpty()) {
            QDBusMessage signal = QDBusMessage::createSignal(PATH, PROPERTIES, QStringLiteral("PropertiesChanged"));
            signal << PLAYER << changed << QStringList();
            QDBusConnection::sessionBus().send(signal);
        }
        // A jump within the same film is announced by itself
        if (m_track && m_track == before && qAbs(m_position - expected) > 1.5) {
            QDBusMessage signal = QDBusMessage::createSignal(PATH, PLAYER, QStringLiteral("Seeked"));
            signal << micro(m_position);
            QDBusConnection::sessionBus().send(signal);
        }
    }

    QString introspect(const QString &path) const override
    {
        if (path != PATH)
            return QString();
        return QStringLiteral(
            "<interface name=\"org.mpris.MediaPlayer2\">"
            "<method name=\"Raise\"/><method name=\"Quit\"/>"
            "<property name=\"CanQuit\" type=\"b\" access=\"read\"/>"
            "<property name=\"CanRaise\" type=\"b\" access=\"read\"/>"
            "<property name=\"HasTrackList\" type=\"b\" access=\"read\"/>"
            "<property name=\"Identity\" type=\"s\" access=\"read\"/>"
            "<property name=\"DesktopEntry\" type=\"s\" access=\"read\"/>"
            "<property name=\"SupportedUriSchemes\" type=\"as\" access=\"read\"/>"
            "<property name=\"SupportedMimeTypes\" type=\"as\" access=\"read\"/>"
            "</interface>"
            "<interface name=\"org.mpris.MediaPlayer2.Player\">"
            "<method name=\"Next\"/><method name=\"Previous\"/><method name=\"Pause\"/>"
            "<method name=\"PlayPause\"/><method name=\"Stop\"/><method name=\"Play\"/>"
            "<method name=\"Seek\"><arg name=\"Offset\" type=\"x\" direction=\"in\"/></method>"
            "<method name=\"SetPosition\"><arg name=\"TrackId\" type=\"o\" direction=\"in\"/>"
            "<arg name=\"Position\" type=\"x\" direction=\"in\"/></method>"
            "<signal name=\"Seeked\"><arg name=\"Position\" type=\"x\"/></signal>"
            "<property name=\"PlaybackStatus\" type=\"s\" access=\"read\"/>"
            "<property name=\"Rate\" type=\"d\" access=\"readwrite\"/>"
            "<property name=\"MinimumRate\" type=\"d\" access=\"read\"/>"
            "<property name=\"MaximumRate\" type=\"d\" access=\"read\"/>"
            "<property name=\"Metadata\" type=\"a{sv}\" access=\"read\"/>"
            "<property name=\"Volume\" type=\"d\" access=\"readwrite\"/>"
            "<property name=\"Position\" type=\"x\" access=\"read\"/>"
            "<property name=\"CanGoNext\" type=\"b\" access=\"read\"/>"
            "<property name=\"CanGoPrevious\" type=\"b\" access=\"read\"/>"
            "<property name=\"CanPlay\" type=\"b\" access=\"read\"/>"
            "<property name=\"CanPause\" type=\"b\" access=\"read\"/>"
            "<property name=\"CanSeek\" type=\"b\" access=\"read\"/>"
            "<property name=\"CanControl\" type=\"b\" access=\"read\"/>"
            "</interface>");
    }

    bool handleMessage(const QDBusMessage &message, const QDBusConnection &bus) override
    {
        const QString interface = message.interface(), member = message.member();
        const QVariantList args = message.arguments();
        const QString signature = message.signature();
        QVariantList reply;

        if (interface == PROPERTIES) {
            if (member == QLatin1String("GetAll") && signature == QLatin1String("s")) {
                reply << QVariant(of(args.at(0).toString()));
            } else if (member == QLatin1String("Get") && signature == QLatin1String("ss")) {
                const QVariantMap map = of(args.at(0).toString());
                const QString name = args.at(1).toString();
                if (!map.contains(name))
                    return bus.send(message.createErrorReply(QDBusError::UnknownProperty, name));
                reply << QVariant::fromValue(QDBusVariant(map.value(name)));
            } else if (member == QLatin1String("Set") && signature == QLatin1String("ssv")) {
                const QString name = args.at(1).toString();
                const QVariant value = args.at(2).value<QDBusVariant>().variant();
                if (args.at(0).toString() != PLAYER || value.userType() != QMetaType::Double
                    || (name != QLatin1String("Volume") && name != QLatin1String("Rate")))
                    return bus.send(message.createErrorReply(QDBusError::PropertyReadOnly, name));
                asked.enqueue({name == QLatin1String("Volume") ? Volume : Rate, value.toDouble(), 0});
            } else {
                return false;
            }
        } else if (interface == ROOT || (interface.isEmpty() && (member == QLatin1String("Raise") || member == QLatin1String("Quit")))) {
            const auto windows = QGuiApplication::topLevelWindows();
            if (member == QLatin1String("Raise")) {
                for (QWindow *window : windows) {
                    window->raise();
                    window->requestActivate();
                }
            } else if (member == QLatin1String("Quit")) {
                // Closing the window, so that the place in the film is kept
                for (QWindow *window : windows)
                    window->close();
            } else {
                return false;
            }
        } else if (interface == PLAYER || interface.isEmpty()) {
            static const QHash<QString, int> plain{
                {QStringLiteral("Play"), Play}, {QStringLiteral("Pause"), Pause}, {QStringLiteral("PlayPause"), PlayPause},
                {QStringLiteral("Stop"), Stop}, {QStringLiteral("Next"), Next}, {QStringLiteral("Previous"), Previous}};
            if (plain.contains(member) && signature.isEmpty()) {
                asked.enqueue({plain.value(member), 0, 0});
            } else if (member == QLatin1String("Seek") && signature == QLatin1String("x")) {
                asked.enqueue({SeekBy, args.at(0).toLongLong() / 1e6, 0});
            } else if (member == QLatin1String("SetPosition") && signature == QLatin1String("ox")) {
                // For a film no longer playing this is to be ignored
                if (m_track && args.at(0).value<QDBusObjectPath>().path() == trackPath(m_track))
                    asked.enqueue({SeekTo, args.at(1).toLongLong() / 1e6, m_track});
            } else {
                return false;
            }
        } else {
            return false;
        }
        // A remote control that runs wild does not fill the memory
        while (asked.size() > 64)
            asked.dequeue();
        return bus.send(message.createReply(reply));
    }

private:
    static qlonglong micro(double seconds) { return static_cast<qlonglong>(seconds * 1e6); }

    QVariantMap of(const QString &interface) const
    {
        if (interface == PLAYER)
            return player();
        if (interface != ROOT)
            return {};
        return {{QStringLiteral("CanQuit"), true},
                {QStringLiteral("CanRaise"), true},
                {QStringLiteral("HasTrackList"), false},
                {QStringLiteral("Identity"), QStringLiteral("Videos")},
                {QStringLiteral("DesktopEntry"), QStringLiteral("org.umfa.videos")},
                {QStringLiteral("SupportedUriSchemes"), QStringList()},
                {QStringLiteral("SupportedMimeTypes"), QStringList()}};
    }

    QVariantMap player() const
    {
        QVariantMap metadata{{QStringLiteral("mpris:trackid"), QVariant::fromValue(QDBusObjectPath(trackPath(m_track)))}};
        if (m_track) {
            metadata.insert(QStringLiteral("xesam:title"), m_title);
            metadata.insert(QStringLiteral("xesam:url"), m_url);
            if (!m_artist.isEmpty())
                metadata.insert(QStringLiteral("xesam:artist"), QStringList{m_artist});
            if (m_duration > 0)
                metadata.insert(QStringLiteral("mpris:length"), micro(m_duration));
        }
        const bool open = m_track != 0;
        return {{QStringLiteral("PlaybackStatus"), m_status == 1 ? QStringLiteral("Playing") : m_status == 2 ? QStringLiteral("Paused") : QStringLiteral("Stopped")},
                {QStringLiteral("Rate"), m_rate},
                {QStringLiteral("MinimumRate"), 0.25},
                {QStringLiteral("MaximumRate"), 3.0},
                {QStringLiteral("Metadata"), metadata},
                {QStringLiteral("Volume"), m_volume},
                {QStringLiteral("Position"), micro(m_position)},
                {QStringLiteral("CanGoNext"), m_next},
                {QStringLiteral("CanGoPrevious"), m_previous},
                {QStringLiteral("CanPlay"), open},
                {QStringLiteral("CanPause"), open},
                {QStringLiteral("CanSeek"), open && m_duration > 0},
                {QStringLiteral("CanControl"), true}};
    }

    int m_status = 0;
    unsigned m_track = 0;
    QString m_title, m_artist, m_url;
    double m_position = 0, m_duration = 0, m_rate = 1, m_volume = 1;
    bool m_next = false, m_previous = false;
    QElapsedTimer m_clock;
};

Mpris *mpris = nullptr;

} // namespace

// After the application is made. Without a session bus the player simply has no
// remote control.
extern "C" void umfa_videos_mpris_start()
{
    QDBusConnection bus = QDBusConnection::sessionBus();
    if (!bus.isConnected() || mpris)
        return;
    mpris = new Mpris;
    mpris->setParent(QCoreApplication::instance());
    if (!bus.registerVirtualObject(PATH, mpris))
        return;
    const QString name = QStringLiteral("org.mpris.MediaPlayer2.umfa-videos");
    // A second window takes a name of its own, as MPRIS asks
    if (!bus.registerService(name))
        bus.registerService(name + QStringLiteral(".instance%1").arg(QCoreApplication::applicationPid()));
}

extern "C" void umfa_videos_mpris_show(const Now *now)
{
    if (mpris && now)
        mpris->show(*now);
}

// The next thing asked for, or 0 when there is nothing more
extern "C" int umfa_videos_mpris_take(double *value, unsigned *track)
{
    if (!mpris || mpris->asked.isEmpty())
        return Nothing;
    const Asked next = mpris->asked.dequeue();
    *value = next.value;
    *track = next.track;
    return next.what;
}
