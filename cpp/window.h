#pragma once

#include <QtQuick/QQuickView>

#include <cstdint>
#include <memory>

#include "rust/cxx.h"

namespace hearth::boxes {

class Desk;
struct DeskSetup;

// The only window, over the whole screen.
class Window : public QQuickView
{
    Q_OBJECT

public:
    // The desk must outlive the window.
    explicit Window(Desk &desk);

    // False when the view cannot be loaded.
    bool open();

private:
    Desk &m_desk;
};

std::unique_ptr<Desk> newDesk(DeskSetup setup);
std::unique_ptr<Window> newWindow(Desk &desk);

// The languages of the system, the one it prefers first.
::rust::Vec<::rust::String> languages();

// Shows the interface in this language. The data must outlive the application.
void installTranslation(::rust::Slice<const std::uint8_t> translation);

} // namespace hearth::boxes
