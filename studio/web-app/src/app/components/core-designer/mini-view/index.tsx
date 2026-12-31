import { FunctionComponent, memo, useState, useCallback } from 'react';
import { darken, styled } from '@mui/material/styles';

import { useTabSelector } from '../../lib/use-tab-selector';
import { LAYER_SIZE } from '../drawing/defs';
import { Layer } from '../drawing/konva';
import { Point } from '../drawing/types';
import { useViewInfo } from '../drawing/view-info';
import SquareBox from './square-box';
import Canvas from './canvas';
import Component from './component';
import MainViewMark from './main-view-mark';
import { usePosition } from '../drawing/viewport-manips';

import { getComponentIds } from '../../../store/core-designer/selectors';

const Root = styled(SquareBox)(({ theme }) => ({
  border: `1px solid ${darken(theme.palette.background.paper, 0.1)}`,
  position: 'relative',
}));

const MiniView: FunctionComponent = () => {
  const { viewInfo } = useViewInfo();
  const [size, setSize] = useState(1);
  const scale = size / LAYER_SIZE;
  const clickHandler = useClickHandler(scale);

  return (
    <Root adjust='height'>
      <Canvas size={size} scale={scale} onSizeChange={setSize} onClick={clickHandler}>

        <Layer listening={false}>
          <Components />
        </Layer>

        {/* apart, as it is redrawn each time the main view moves */}
        <Layer listening={false}>
          <MainViewMark viewport={viewInfo.viewport} scale={scale} />
        </Layer>

      </Canvas>
    </Root>
  );
};

export default MiniView;

function useClickHandler(scale: number) {
  const { setLayerPosition } = usePosition();

  return useCallback((pos: Point) => {
    const layerPosition = {
      x: pos.x / scale,
      y: pos.y / scale,
    };

    setLayerPosition(layerPosition);

  }, [scale, setLayerPosition]);
}

// The list is read inside the canvas, which is rendered after the rest of the page:
// received from outside, it could still contain items deleted from the store
const Components = memo(() => {
  const componentIds = useTabSelector(getComponentIds);
  return componentIds.map(id => (
    <Component key={id} componentId={id} />
  ));
});
