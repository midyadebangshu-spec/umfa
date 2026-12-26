// The one part of the player that must be C++: the item mpv draws the picture into.
// Qt has no way to write such an item in Rust. Everything about playing is in src/.
#pragma once

#include <QtQuick/QQuickFramebufferObject>
#include <mpv/client.h>

class MpvView : public QQuickFramebufferObject
{
    Q_OBJECT
    // The address of the mpv player that the Rust side owns
    Q_PROPERTY(quint64 handle READ handle WRITE setHandle NOTIFY handleChanged)

public:
    Renderer *createRenderer() const override;
    quint64 handle() const { return m_handle; }
    void setHandle(quint64 handle);
    mpv_handle *mpv() const { return reinterpret_cast<mpv_handle *>(static_cast<quintptr>(m_handle)); }

Q_SIGNALS:
    void handleChanged();
    // mpv can now draw: a file may be opened. Or it cannot draw at all
    void ready();
    void failed();

private:
    quint64 m_handle = 0;
};
