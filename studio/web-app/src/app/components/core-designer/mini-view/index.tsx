import React, { FunctionComponent, useState, useCallback } from 'react';
import { darken } from '@mui/material/styles';
import { makeStyles } from 'tss-react/mui';

import { useTabSelector } from '../../lib/use-tab-selector';
import { LAYER_SIZE } from '../drawing/defs';
import { Point } from '../drawing/types';
import SquareBox from './square-box';
import Canvas from './canvas';
import Component from './component';
import MainViewMark from './main-view-mark';
import { usePosition } from '../drawing/viewport-manips';

import { getComponentIds } from '../../../store/core-designer/selectors';

export interface MiniViewProps {
  className?: string;
}

const useStyles = makeStyles()((theme) => ({
  container: {
    borderWidth: 1,
    borderStyle: 'solid',
    borderColor: darken(theme.palette.background.paper, 0.1),
    position: 'relative',
  }
}));

const MiniView: FunctionComponent<MiniViewProps> = ({ className }) => {
  const { classes, cx } = useStyles();
  const [size, setSize] = useState(1);
  const scale = size / LAYER_SIZE;
  const clickHandler = useClickHandler(scale);

  return (
    <SquareBox adjust='height' className={cx(classes.container, className)}>
      <Canvas size={size} scale={scale} onSizeChange={setSize} onClick={clickHandler}>

        <Components />

        <MainViewMark scale={scale}/>

      </Canvas>
    </SquareBox>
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
const Components: FunctionComponent = () => {
  const componentIds = useTabSelector(getComponentIds);
  return componentIds.map(id => (
    <Component key={id} componentId={id} />
  ));
};
