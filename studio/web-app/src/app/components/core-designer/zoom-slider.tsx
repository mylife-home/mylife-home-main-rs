import React, { FunctionComponent } from 'react';

import Slider from '@mui/material/Slider';
import Tooltip from '@mui/material/Tooltip';

import { useZoom } from './drawing/viewport-manips';

interface ZoomSliderProps {
  className?: string;
}

const ZoomSlider: FunctionComponent<ZoomSliderProps> = ({ className }) => {
  const { zoom, slideZoom } = useZoom();
  
  const handleSlideZoom = (e: Event, newZoom: number) => {
    if (newZoom !== zoom) {
      slideZoom(newZoom);
    }
  };

  return (
    <div className={className}>
      <Tooltip title={`${zoom} %`}>
        <Slider min={10} max={100} step={10} value={zoom} onChange={handleSlideZoom} />
      </Tooltip>
    </div>
  );
};

export default ZoomSlider;
