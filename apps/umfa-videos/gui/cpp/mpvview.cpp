#include "mpvview.h"

#include <clocale>

#include <QtDBus/QDBusConnection>
#include <QtDBus/QDBusMessage>
#include <QtDBus/QDBusReply>
#include <QtGui/QOpenGLContext>
#include <QtOpenGL/QOpenGLFramebufferObject>
#include <QtQml/qqml.h>
#include <QtQuick/QQuickOpenGLUtils>
#include <QtQuick/QQuickWindow>
#include <mpv/render_gl.h>

namespace {

void *address(void *, const char *name)
{
    QOpenGLContext *context = QOpenGLContext::currentContext();
    return context ? reinterpret_cast<void *>(context->getProcAddress(name)) : nullptr;
}

// Called by mpv from a thread of its own when there is a new picture
void updated(void *view)
{
    QMetaObject::invokeMethod(static_cast<MpvView *>(view), "update", Qt::QueuedConnection);
}

class MpvRenderer : public QQuickFramebufferObject::Renderer
{
public:
    ~MpvRenderer() override
    {
        if (m_context)
            mpv_render_context_free(m_context);
    }

    void synchronize(QQuickFramebufferObject *item) override
    {
        m_view = static_cast<MpvView *>(item);
    }

    void render() override
    {
        if (!m_context && !m_tried)
            create();
        if (!m_context)
            return;
        QOpenGLFramebufferObject *target = framebufferObject();
        mpv_opengl_fbo picture{static_cast<int>(target->handle()), target->width(), target->height(), 0};
        int flip = 0;
        mpv_render_param params[] = {
            {MPV_RENDER_PARAM_OPENGL_FBO, &picture},
            {MPV_RENDER_PARAM_FLIP_Y, &flip},
            {MPV_RENDER_PARAM_INVALID, nullptr},
        };
        QQuickOpenGLUtils::resetOpenGLState();
        mpv_render_context_render(m_context, params);
        QQuickOpenGLUtils::resetOpenGLState();
    }

private:
    void create()
    {
        if (!m_view || !m_view->mpv())
            return;
        m_tried = true;
        mpv_opengl_init_params gl{address, nullptr};
        mpv_render_param params[] = {
            {MPV_RENDER_PARAM_API_TYPE, const_cast<char *>(MPV_RENDER_API_TYPE_OPENGL)},
            {MPV_RENDER_PARAM_OPENGL_INIT_PARAMS, &gl},
            {MPV_RENDER_PARAM_INVALID, nullptr},
        };
        const bool made = mpv_render_context_create(&m_context, m_view->mpv(), params) >= 0;
        if (made)
            mpv_render_context_set_update_callback(m_context, updated, m_view);
        else
            m_context = nullptr;
        QMetaObject::invokeMethod(m_view, made ? "ready" : "failed", Qt::QueuedConnection);
    }

    MpvView *m_view = nullptr;
    mpv_render_context *m_context = nullptr;
    bool m_tried = false;
};

} // namespace

QQuickFramebufferObject::Renderer *MpvView::createRenderer() const
{
    return new MpvRenderer;
}

void MpvView::setHandle(quint64 handle)
{
    if (handle == m_handle)
        return;
    m_handle = handle;
    Q_EMIT handleChanged();
    update();
}

// Before the screen is loaded and before mpv is made
extern "C" void umfa_videos_setup()
{
    // mpv refuses to start where numbers are written with a decimal comma
    std::setlocale(LC_NUMERIC, "C");
    // mpv draws with OpenGL, so the whole window must
    QQuickWindow::setGraphicsApi(QSGRendererInterface::OpenGL);
    qmlRegisterType<MpvView>("org.umfa.mpv", 1, 0, "MpvView");
}

// Keeps the screen from dimming or locking while a film plays
extern "C" void umfa_videos_awake(bool on)
{
    static uint cookie = 0;
    static bool held = false;
    if (on == held)
        return;
    QDBusMessage call = QDBusMessage::createMethodCall(
        QStringLiteral("org.freedesktop.ScreenSaver"), QStringLiteral("/org/freedesktop/ScreenSaver"),
        QStringLiteral("org.freedesktop.ScreenSaver"), on ? QStringLiteral("Inhibit") : QStringLiteral("UnInhibit"));
    if (on) {
        call << QStringLiteral("Videos") << QStringLiteral("A video is playing");
        QDBusReply<uint> reply = QDBusConnection::sessionBus().call(call, QDBus::Block, 500);
        if (reply.isValid()) {
            cookie = reply.value();
            held = true;
        }
    } else {
        call << cookie;
        QDBusConnection::sessionBus().call(call, QDBus::NoBlock);
        held = false;
    }
}
