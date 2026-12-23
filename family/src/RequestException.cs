namespace Hearth.Boxes.Family;

/// <summary>The request cannot be answered, for a reason that its sender can log.</summary>
internal sealed class RequestException(string message) : Exception(message);
