
import os
from dataclasses import dataclass
from typing import Optional

import cv2
import mediapipe as mp
from mediapipe.tasks import python
from mediapipe.tasks.python import vision as mp_vision

DEFAULT_MODEL = os.path.join(
    os.path.dirname(os.path.abspath(__file__)),
    "models", "blaze_face_short_range.tflite",
)


@dataclass
class FaceResult:
    box: tuple        # (x1, y1, x2, y2) in pixels
    cx: int           # face center, pixels
    cy: int
    err_x: float      # -0.5..+0.5, + = face right of frame center
    err_y: float      # -0.5..+0.5, + = face below frame center
    score: float


class FaceTracker:
    def __init__(self, model_path: str = DEFAULT_MODEL, min_confidence: float = 0.5):
        options = mp_vision.FaceDetectorOptions(
            base_options=python.BaseOptions(model_asset_path=model_path),
            running_mode=mp_vision.RunningMode.IMAGE,
            min_detection_confidence=min_confidence,
        )
        self.detector = mp_vision.FaceDetector.create_from_options(options)

    def process(self, frame) -> Optional[FaceResult]:
        """Takes a BGR frame. Returns the best face, or None if no face."""
        h, w = frame.shape[:2]
        rgb = cv2.cvtColor(frame, cv2.COLOR_BGR2RGB)
        res = self.detector.detect(
            mp.Image(image_format=mp.ImageFormat.SRGB, data=rgb)
        )
        if not res.detections:
            return None

        d = max(res.detections, key=lambda d: d.categories[0].score)
        b = d.bounding_box
        x1, y1 = max(0, b.origin_x), max(0, b.origin_y)
        x2, y2 = min(w, b.origin_x + b.width), min(h, b.origin_y + b.height)
        cx, cy = (x1 + x2) // 2, (y1 + y2) // 2

        return FaceResult(
            box=(x1, y1, x2, y2), cx=cx, cy=cy,
            err_x=(cx - w / 2) / w,
            err_y=(cy - h / 2) / h,
            score=d.categories[0].score,
        )

    def draw(self, frame, r: Optional[FaceResult]):
        """Overlay for debugging. Modifies frame in place."""
        h, w = frame.shape[:2]
        cv2.circle(frame, (w // 2, h // 2), 6, (255, 0, 0), 1)
        if r is None:
            return frame
        x1, y1, x2, y2 = r.box
        cv2.rectangle(frame, (x1, y1), (x2, y2), (0, 255, 0), 2)
        cv2.circle(frame, (r.cx, r.cy), 5, (0, 0, 255), -1)
        cv2.line(frame, (w // 2, h // 2), (r.cx, r.cy), (0, 255, 255), 1)
        cv2.putText(frame, f"err=({r.err_x:+.2f}, {r.err_y:+.2f})", (10, 25),
                    cv2.FONT_HERSHEY_SIMPLEX, 0.6, (0, 255, 255), 2)
        return frame

    def close(self):
        self.detector.close()


if __name__ == "__main__":
    tracker = FaceTracker()
    cap = cv2.VideoCapture(0)
    print("Press 'q' to exit.")
    while cap.isOpened():
        ok, frame = cap.read()
        if not ok:
            continue
        frame = cv2.flip(frame, 1)   # demo only: mirror view for comfort
        r = tracker.process(frame)
        tracker.draw(frame, r)
        if r:
            print(f"center=({r.cx},{r.cy}) err=({r.err_x:+.2f},{r.err_y:+.2f})")
        cv2.imshow("vision.py demo", frame)
        if cv2.waitKey(1) & 0xFF == ord("q"):
            break
    cap.release()
    cv2.destroyAllWindows()
    tracker.close()