'use client';
// Pan and zoom for a diagram on its stage: pointer drag, two-finger pinch,
// wheel, the zoom buttons and the keyboard all move one view transform, so the
// drawing itself is never laid out again. Used by DiagramStage.
import { useCallback, useRef, useState } from 'react';
import {
  INITIAL_DIAGRAM_VIEW,
  panDiagram,
  zoomDiagramAt,
  type DiagramView,
} from '@/shared/diagram/diagramViewport';

type Gesture =
  | { kind: 'pan'; px: number; py: number; view: DiagramView }
  | { kind: 'pinch'; distance: number; mx: number; my: number; view: DiagramView };

function distance(a: { x: number; y: number }, b: { x: number; y: number }): number {
  return Math.hypot(b.x - a.x, b.y - a.y);
}

function midpoint(a: { x: number; y: number }, b: { x: number; y: number }) {
  return { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
}

export function useDiagramViewport() {
  const viewportRef = useRef<HTMLDivElement>(null);
  const [view, setViewState] = useState<DiagramView>(INITIAL_DIAGRAM_VIEW);
  const viewRef = useRef<DiagramView>(INITIAL_DIAGRAM_VIEW);
  const pointersRef = useRef(new Map<number, { x: number; y: number }>());
  const gestureRef = useRef<Gesture | null>(null);

  const setView = useCallback((next: DiagramView) => {
    viewRef.current = next;
    setViewState(next);
  }, []);

  const resetView = useCallback(() => setView(INITIAL_DIAGRAM_VIEW), [setView]);

  const zoomAtViewportPoint = useCallback(
    (clientX: number, clientY: number, factor: number) => {
      const rect = viewportRef.current?.getBoundingClientRect();
      if (!rect) return;
      const fx = clientX - (rect.left + rect.width / 2);
      const fy = clientY - (rect.top + rect.height / 2);
      setView(zoomDiagramAt(viewRef.current, fx, fy, factor));
    },
    [setView],
  );

  const zoomFromCenter = useCallback(
    (factor: number) => setView(zoomDiagramAt(viewRef.current, 0, 0, factor)),
    [setView],
  );

  const beginGesture = () => {
    const points = Array.from(pointersRef.current.values());
    if (points.length >= 2) {
      const mid = midpoint(points[0], points[1]);
      gestureRef.current = {
        kind: 'pinch',
        distance: Math.max(1, distance(points[0], points[1])),
        mx: mid.x,
        my: mid.y,
        view: viewRef.current,
      };
    } else if (points.length === 1) {
      gestureRef.current = { kind: 'pan', px: points[0].x, py: points[0].y, view: viewRef.current };
    } else {
      gestureRef.current = null;
    }
  };

  const onPointerDown = (event: React.PointerEvent<HTMLDivElement>) => {
    if (event.pointerType === 'mouse' && event.button !== 0) return;
    pointersRef.current.set(event.pointerId, { x: event.clientX, y: event.clientY });
    event.currentTarget.setPointerCapture(event.pointerId);
    beginGesture();
  };

  const onPointerMove = (event: React.PointerEvent<HTMLDivElement>) => {
    if (!pointersRef.current.has(event.pointerId)) return;
    pointersRef.current.set(event.pointerId, { x: event.clientX, y: event.clientY });
    const gesture = gestureRef.current;
    const points = Array.from(pointersRef.current.values());
    if (!gesture) return;
    if (gesture.kind === 'pinch' && points.length >= 2) {
      const mid = midpoint(points[0], points[1]);
      const factor = distance(points[0], points[1]) / gesture.distance;
      const rect = viewportRef.current?.getBoundingClientRect();
      if (!rect) return;
      const fx = gesture.mx - (rect.left + rect.width / 2);
      const fy = gesture.my - (rect.top + rect.height / 2);
      const zoomed = zoomDiagramAt(gesture.view, fx, fy, factor);
      setView(panDiagram(zoomed, mid.x - gesture.mx, mid.y - gesture.my));
    } else if (gesture.kind === 'pan' && points.length === 1) {
      setView(panDiagram(gesture.view, event.clientX - gesture.px, event.clientY - gesture.py));
    }
  };

  const onPointerEnd = (event: React.PointerEvent<HTMLDivElement>) => {
    pointersRef.current.delete(event.pointerId);
    beginGesture();
  };

  const onKeyDown = (event: React.KeyboardEvent<HTMLDivElement>) => {
    const panStep = event.shiftKey ? 96 : 48;
    let next: DiagramView | undefined;
    if (event.key === '+' || event.key === '=') next = zoomDiagramAt(viewRef.current, 0, 0, 1.2);
    else if (event.key === '-') next = zoomDiagramAt(viewRef.current, 0, 0, 1 / 1.2);
    else if (event.key === '0') next = INITIAL_DIAGRAM_VIEW;
    else if (event.key === 'ArrowLeft') next = panDiagram(viewRef.current, panStep, 0);
    else if (event.key === 'ArrowRight') next = panDiagram(viewRef.current, -panStep, 0);
    else if (event.key === 'ArrowUp') next = panDiagram(viewRef.current, 0, panStep);
    else if (event.key === 'ArrowDown') next = panDiagram(viewRef.current, 0, -panStep);
    if (!next) return;
    event.preventDefault();
    setView(next);
  };

  const onWheel = (event: React.WheelEvent<HTMLDivElement>) => {
    event.preventDefault();
    zoomAtViewportPoint(event.clientX, event.clientY, Math.exp(-event.deltaY * 0.0015));
  };

  return {
    viewportRef,
    view,
    resetView,
    zoomFromCenter,
    handlers: {
      onWheel,
      onDoubleClick: resetView,
      onPointerDown,
      onPointerMove,
      onPointerUp: onPointerEnd,
      onPointerCancel: onPointerEnd,
      onKeyDown,
    },
  };
}
