import { FunctionComponent, PropsWithChildren, RefObject, useContext, useLayoutEffect, useRef } from 'react';

import { ComponentMoveContext } from '../component-move';
import { Konva, Group } from './konva';
import { Bounds, DrawnBoundsContext } from './culled-group';
import { LAYER_SIZE } from './defs';
import { Rectangle } from './types';
import { useDrawnArea } from './view-info';

const IDLE_DELAY = 200;
const LAYER_MARGIN = 10; // borders and arrows can exceed the layer a little
const IMAGE_EXTENSION = 0.5; // the larger, the more memory, but the less often it is created again

interface Image {
  area: Rectangle; // drawn area at the creation
  bounds: Bounds; // part of the layer in the image
}

/**
 * Shows its children as a single image while the view or the selected components move,
 * instead of drawing each of them on each frame.
 *
 * The image has the pixels of the screen, so it looks the same.
 * The children must not move themselves, and their other changes are only shown after the move.
 */
const MovingImage: FunctionComponent<PropsWithChildren> = ({ children }) => {
  const groupRef = useRef<Konva.Group>(null);
  const controlRef = useRef<ImageControl>(null);
  const drawnBoundsRef = useRef<Bounds>(null);
  const area = useDrawnArea();
  const { delta } = useContext(ComponentMoveContext);

  useLayoutEffect(() => {
    const control = new ImageControl(groupRef.current!, drawnBoundsRef);
    controlRef.current = control;
    return () => control.close();
  }, []);

  useLayoutEffect(() => {
    controlRef.current!.area = area;
  }, [area]);

  useLayoutEffect(() => {
    if (delta) {
      controlRef.current!.move();
    }
  }, [delta]);

  return (
    <DrawnBoundsContext.Provider value={drawnBoundsRef}>
      <Group ref={groupRef}>
        {children}
      </Group>
    </DrawnBoundsContext.Provider>
  );
};

export default MovingImage;

/** Listens to Konva rather than to the React view info, which would scan all the children on each move. */
class ImageControl {
  area!: Rectangle; // set right after the creation
  private image: Image | null = null;
  private scale: number;
  private moving = false;
  private timer: ReturnType<typeof setTimeout> | undefined;
  private readonly stage: Konva.Stage;
  private readonly layer: Konva.Layer;

  constructor(private readonly group: Konva.Group, private readonly drawnBoundsRef: RefObject<Bounds | null>) {
    this.stage = group.getStage()!;
    this.layer = group.getLayer()!;
    this.scale = this.stage.scaleX();

    this.stage.on('xChange yChange', this.move);
    this.layer.on('beforeDraw', this.prepareDraw);
  }

  close() {
    clearTimeout(this.timer);
    this.stage.off('xChange yChange', this.move);
    this.layer.off('beforeDraw', this.prepareDraw);
  }

  readonly move = () => {
    this.moving = true;
    clearTimeout(this.timer);
    this.timer = setTimeout(this.stop, IDLE_DELAY);
  };

  private readonly stop = () => {
    this.moving = false;
    clearTimeout(this.timer);

    if (this.image) {
      this.image = null;
      this.group.clearCache();
    }
  };

  private readonly prepareDraw = () => {
    const scale = this.stage.scaleX();

    if (scale !== this.scale) {
      // zooming also moves the view, but each step needs another image
      this.scale = scale;
      this.stop();
    } else if (this.moving && !this.isImageUsable()) {
      this.createImage();
    }

    // The click areas of the image are drawn later, so with the same bounds
    this.drawnBoundsRef.current = this.image ? this.image.bounds : this.computeBounds(0);
  };

  private isImageUsable() {
    if (!this.image || this.image.area !== this.area) {
      return false;
    }

    const { bounds } = this.image;
    const visible = this.computeBounds(0);
    return bounds.left <= visible.left && bounds.top <= visible.top && bounds.right >= visible.right && bounds.bottom >= visible.bottom;
  }

  /** What is on the screen, extended by a part of its size on each side */
  private computeBounds(extension: number): Bounds {
    const { stage, area, scale } = this;
    const width = stage.width() / scale;
    const height = stage.height() / scale;
    const x = -stage.x() / scale;
    const y = -stage.y() / scale;

    return {
      left: Math.max(x - width * extension, area.x, -LAYER_MARGIN),
      top: Math.max(y - height * extension, area.y, -LAYER_MARGIN),
      right: Math.min(x + width * (1 + extension), area.x + area.width, LAYER_SIZE + LAYER_MARGIN),
      bottom: Math.min(y + height * (1 + extension), area.y + area.height, LAYER_SIZE + LAYER_MARGIN),
    };
  }

  private createImage() {
    const { stage, scale } = this;
    const bounds = this.computeBounds(IMAGE_EXTENSION);
    bounds.left = alignOnPixel(bounds.left, stage.x(), scale);
    bounds.top = alignOnPixel(bounds.top, stage.y(), scale);
    this.image = { area: this.area, bounds };
    this.drawnBoundsRef.current = bounds;

    this.cacheGroup({
      x: bounds.left,
      y: bounds.top,
      width: bounds.right - bounds.left,
      height: bounds.bottom - bounds.top,
      pixelRatio: scale * Konva.pixelRatio,
      hitCanvasPixelRatio: scale,
    });
  }

  /**
   * The page style applies to the texts of a canvas (letter spacing, smoothing) only when it is in the page.
   * So the image is put there while it is drawn, for its texts to be the same as on the screen.
   */
  private cacheGroup(config: Parameters<Konva.Group['cache']>[0]) {
    const { group, stage } = this;
    const drawScene = group.drawScene;

    group.drawScene = (canvas, top) => {
      const element = canvas!._canvas; // always given by cache()
      stage.content.append(element);

      try {
        return drawScene.call(group, canvas, top);
      } finally {
        element.remove();
      }
    };

    try {
      group.cache(config);
    } finally {
      group.drawScene = drawScene;
    }
  }
}

// The image must start on a pixel of the screen, else it is blurred
function alignOnPixel(layerPosition: number, stagePosition: number, scale: number) {
  const ratio = Konva.pixelRatio;
  const position = layerPosition * scale + stagePosition;
  return (Math.floor(position * ratio) / ratio - stagePosition) / scale;
}
