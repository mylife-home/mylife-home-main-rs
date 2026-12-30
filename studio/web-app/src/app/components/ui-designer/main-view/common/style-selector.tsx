import React, { FunctionComponent, useState, useMemo } from 'react';
import { useSelector } from 'react-redux';
import { styled } from '@mui/material/styles';
import Typography from '@mui/material/Typography';
import Tooltip from '@mui/material/Tooltip';
import IconButton from '@mui/material/IconButton';
import Menu from '@mui/material/Menu';
import MenuItem from '@mui/material/MenuItem';
import AddIcon from '@mui/icons-material/Add';
import ClearIcon from '@mui/icons-material/Clear';

import { useTabSelector } from '../../../lib/use-tab-selector';
import { AppState } from '../../../../store/types';
import { getStyle, getStylesIds } from '../../../../store/ui-designer/selectors';

const ValueRoot = styled('div')({
  display: 'flex',
  alignItems: 'center',

  '&& > :not(:last-child)': {
    flex: '1 1 auto',
  },
});

const StyleSelector: FunctionComponent<{ value: string[], onChange: (value: string[]) => void; }> = ({ value, onChange }) => {
  const handleDelete = (id: string) => {
    onChange(value.filter(item => item !== id));
  };

  const handleAdd = (id: string) => {
    onChange([...value, id]);
  }
  
  return (
    <>
      {value.map(id => 
        <StyleValue key={id} id={id} onDelete={() => handleDelete(id)} />
      )}

      <NewStyleValueButton existing={value} onAdd={id => handleAdd(id)} />
    </>
  );
};

export default StyleSelector;

const StyleValue: FunctionComponent<{ id: string; onDelete: () => void; }> = ({ id, onDelete }) => {
  const style = useSelector((state: AppState) => getStyle(state, id));

  return (
    <ValueRoot>
      <Typography>{style.styleId}</Typography>

      <Tooltip title="Supprimer l'élément de style">
        <IconButton sx={{ color: 'error.main', p: 0.5, m: -0.5 }} onClick={onDelete}>
          <ClearIcon />
        </IconButton>
      </Tooltip>
    </ValueRoot>
  );
};

const NewStyleValueButton: FunctionComponent<{ existing: string[]; onAdd: (id: string) => void; }> = ({ existing, onAdd }) => {
  const [anchorEl, setAnchorEl] = useState<HTMLButtonElement | null>(null);

  const allStyles = useTabSelector(getStylesIds);

  const stylesIds = useMemo(() => {
    const set = new Set(existing);
    return allStyles.filter(id => !set.has(id));
  }, [allStyles, existing]);

  const handleClick = (event: React.MouseEvent<HTMLButtonElement>) => {
    setAnchorEl(event.currentTarget);
  };

  const handleClose = () => {
    setAnchorEl(null);
  };

  const handleItemClick = (id: string) => {
    handleClose();
    onAdd(id);
  };

  return (
    <>
      <Tooltip title="Nouveau élément de style">
        <IconButton sx={{ alignSelf: 'flex-start', color: 'success.main', p: 0.5, m: -0.5 }} onClick={handleClick} disabled={stylesIds.length === 0}>
          <AddIcon />
        </IconButton>
      </Tooltip>

      <Menu anchorEl={anchorEl} open={!!anchorEl} onClose={handleClose}>
        {stylesIds.map(id => (
          <StyleMenuItem key={id} id={id} onClick={() => handleItemClick(id)} />
        ))}
      </Menu>
    </>
  );
};

const StyleMenuItem: FunctionComponent<{ id: string; onClick: () => void; }> = ({ id, onClick }) => {
  const style = useSelector((state: AppState) => getStyle(state, id));

  return (
    <MenuItem onClick={onClick}>{style.styleId}</MenuItem>
  );
};
