import { FunctionComponent } from 'react';

import { Rect } from '../drawing/konva';
import { useCanvasTheme } from '../drawing/theme';
import { Rectangle } from '../drawing/types';

export interface MainViewMarkProps {
  viewport: Rectangle;
  scale: number;
}

const MainViewMark: FunctionComponent<MainViewMarkProps> = ({ viewport, scale }) => {
  const theme = useCanvasTheme();

  return (
    <Rect
      x={viewport.x}
      y={viewport.y}
      width={viewport.width}
      height={viewport.height}
      stroke={theme.borderColorSelected}
      strokeWidth={scale > 0 ? 1 / scale : 1}
    />
  );
};

export default MainViewMark;
