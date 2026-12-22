// The QQuickItem under the pixel types (pixelview.rs): it keeps a picture and paints it
// without smoothing. In C++ because painting hands over a raw QPainter*, which Rust could
// only use with hand-written unsafe, and a QQuickItem wants a QQuickItem as parent.
#pragma once

#include <QtCore/QByteArray>
#include <QtCore/QRectF>
#include <QtGui/QImage>
#include <QtGui/QPainter>
#include <QtQuick/QQuickPaintedItem>

#include <cstdint>

class PixelItem : public QQuickPaintedItem
{
public:
    explicit PixelItem(QObject *parent = nullptr)
        : QQuickPaintedItem(qobject_cast<QQuickItem *>(parent))
    {
        // Hard dots on a scaled screen too.
        setSmooth(false);
    }

    // RGBA bytes, width x height; no bytes show nothing.
    void setPicture(const QByteArray &rgba, ::std::int32_t width, ::std::int32_t height)
    {
        const auto *bytes = reinterpret_cast<const uchar *>(rgba.constData());
        // copy(): the bytes belong to the caller.
        m_picture = QImage(bytes, width, height, QImage::Format_RGBA8888).copy();
        update();
    }

    // The part of the picture an item of this size shows, in dots.
    virtual QRectF sourceRect(double width, double height) const = 0;

    void paint(QPainter *painter) override
    {
        const QRectF source = sourceRect(width(), height());
        if (m_picture.isNull() || source.width() <= 0) {
            return;
        }
        const qreal scale = width() / source.width();
        painter->setRenderHint(QPainter::SmoothPixmapTransform, false);
        painter->drawImage(QRectF(0, 0, width(), source.height() * scale), m_picture, source);
    }

private:
    QImage m_picture;
};
