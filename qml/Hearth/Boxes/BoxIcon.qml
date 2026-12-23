import Hearth.Design
import Hearth.Boxes

// An icon that Hearth.Design does not have.
PathShape {
    required property string name

    path: BoxIcons.path(name)
    drawingSize: Icons.viewBoxSize
}
