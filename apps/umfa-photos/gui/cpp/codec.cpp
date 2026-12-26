// Reading and writing picture files is Qt's work, and Qt can only be asked from
// C++. What is done to the picture is in Rust: src/codec.rs, and the core.

#include <QtCore/QFile>
#include <QtGui/QColorSpace>
#include <QtGui/QImage>
#include <QtGui/QImageReader>
#include <QtGui/QImageWriter>

// Hands over the picture the right way up, four bytes a dot
extern "C" bool umfa_photos_load(const char *path, void *into,
                                 void (*take)(void *, const unsigned char *, int, int, int))
{
    // In megabytes; Qt's own limit is under what a large camera takes
    QImageReader::setAllocationLimit(512);
    QImageReader reader(QFile::decodeName(path));
    reader.setDecideFormatFromContent(true);
    reader.setAutoTransform(true);
    QImage image = reader.read();
    if (image.isNull())
        return false;
    // The copy does not say which colours it means, so they must be the usual ones
    const QColorSpace usual(QColorSpace::SRgb);
    if (image.colorSpace().isValid() && image.colorSpace() != usual)
        image.convertToColorSpace(usual);
    image.convertTo(QImage::Format_RGBA8888);
    if (image.isNull())
        return false;
    take(into, image.constBits(), image.width(), image.height(), int(image.bytesPerLine()));
    return true;
}

extern "C" bool umfa_photos_save(const unsigned char *rgba, int width, int height, const char *path,
                                 const char *format)
{
    const QImage whole(rgba, width, height, qsizetype(width) * 4, QImage::Format_RGBA8888);
    QImageWriter writer(QFile::decodeName(path), format);
    if (qstrcmp(format, "jpg") != 0)
        return writer.write(whole);
    writer.setQuality(92);
    return writer.write(whole.convertToFormat(QImage::Format_RGB888));
}
