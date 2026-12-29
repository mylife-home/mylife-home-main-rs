import React, { FunctionComponent } from 'react';
import IconButton from '@mui/material/IconButton';
import Tooltip from '@mui/material/Tooltip';
import AddIcon from '@mui/icons-material/Add';
import RemoveIcon from '@mui/icons-material/Remove';

const Actions: FunctionComponent<{ className?: string; onCollapse: () => void; onExpand: () => void }> = ({ className, onCollapse, onExpand }) => (
  <div className={className}>
    <Tooltip title="Replier tout">
      <IconButton onClick={onCollapse}>
        <RemoveIcon />
      </IconButton>
    </Tooltip>

    <Tooltip title="Déplier le niveau suivant">
      <IconButton onClick={onExpand}>
        <AddIcon />
      </IconButton>
    </Tooltip>
  </div>
);

export default Actions;