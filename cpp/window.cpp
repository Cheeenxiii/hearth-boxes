#include "hearth-boxes/window.h"

#include "hearth-boxes/src/bridge/desk.cxxqt.h"
#include "hearth-boxes/src/bridge/window.cxx.h"

#include <QtCore/QCoreApplication>
#include <QtCore/QLocale>
#include <QtCore/QLoggingCategory>
#include <QtCore/QTranslator>
#include <QtGui/QCursor>
#include <QtGui/QScreen>
#include <QtQml/QQmlError>
#include <QtQuick/QQuickItem>

#include <utility>

namespace hearth::boxes {

namespace {

Q_LOGGING_CATEGORY(lcWindow, "hearth.boxes.window")

} // namespace

Window::Window(Desk &desk)
    : m_desk(desk)
{
    setColor(Qt::black);
    setCursor(Qt::BlankCursor);
    setResizeMode(QQuickView::SizeRootObjectToView);
}

bool Window::open()
{
    setInitialProperties({ { QStringLiteral("desk"), QVariant::fromValue(&m_desk) } });
    setGeometry(screen()->geometry());
    loadFromModule("Hearth.Boxes", "Main");
    if (!rootObject()) {
        for (const QQmlError &error : errors()) {
            qCCritical(lcWindow) << error;
        }
        return false;
    }
    connect(&m_desk, &Desk::left, qApp, &QCoreApplication::quit);
    showFullScreen();
    return true;
}

std::unique_ptr<Desk> newDesk(DeskSetup setup)
{
    return std::make_unique<Desk>(std::move(setup));
}

std::unique_ptr<Window> newWindow(Desk &desk)
{
    return std::make_unique<Window>(desk);
}

::rust::Vec<::rust::String> languages()
{
    ::rust::Vec<::rust::String> languages;
    for (const QString &language : QLocale::system().uiLanguages()) {
        languages.push_back(language.toStdString());
    }
    return languages;
}

void installTranslation(::rust::Slice<const std::uint8_t> translation)
{
    auto *translator = new QTranslator(qApp);
    if (translator->load(translation.data(), static_cast<int>(translation.size()))) {
        QCoreApplication::installTranslator(translator);
    }
}

} // namespace hearth::boxes
