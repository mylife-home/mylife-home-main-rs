import React, { FunctionComponent, useCallback } from 'react';
import Tooltip from '@mui/material/Tooltip';
import IconButton from '@mui/material/IconButton';
import CenterFocusStrongIcon from '@mui/icons-material/CenterFocusStrong';

import { Point } from '../drawing/types';
import { usePosition } from '../drawing/viewport-manips';

interface CenterButtonProps {
  position: Point;
}

const CenterButton: FunctionComponent<CenterButtonProps> = ({ position }) => {
  const setCenter = useSetCenter(position);
  return (
    <Tooltip title="Centrer sur l'élément">
      <IconButton onClick={setCenter}>
        <CenterFocusStrongIcon />
      </IconButton>
    </Tooltip>
  );
};

export default CenterButton;

function useSetCenter(position: Point) {
  const { setLayerPosition } = usePosition();

  return useCallback(
    () => setLayerPosition(position),
    [setLayerPosition, position]
  );
}
