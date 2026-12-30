import React, { FunctionComponent, useState } from 'react';
import { styled } from '@mui/material/styles';
import Button from '@mui/material/Button';
import IconButton from '@mui/material/IconButton';
import Tooltip from '@mui/material/Tooltip';
import Popper from '@mui/material/Popper';
import ClickAwayListener from '@mui/material/ClickAwayListener';
import Paper from '@mui/material/Paper';
import Typography from '@mui/material/Typography';
import DeleteIcon from '@mui/icons-material/Delete';

const ConfirmPaper = styled(Paper)(({ theme }) => ({
  padding: theme.spacing(2),

  '&& > *': {
    margin: theme.spacing(2),
  },
}));

export interface DeleteButtonProps {
  icon?: boolean;
  text?: string;
  disabled?: boolean;
  tooltip?: string;
  confirmText?: string;
  onConfirmed: () => void;
  className?: string;
  disablePortal?: boolean;
}

const DeleteButton: FunctionComponent<DeleteButtonProps> = ({
  icon = false,
  text = null,
  disabled = false,
  tooltip = null,
  confirmText = 'Etes-vous sûr ?',
  onConfirmed,
  className,
  disablePortal,
}) => {
  const [anchorEl, setAnchorEl] = useState<HTMLElement | null>(null);
  const [tooltipOpen, setTooltipOpen] = useState(false);

  const handleButtonClick = (e: React.MouseEvent<HTMLElement>) => setAnchorEl(e.currentTarget);
  const handleClose = () => setAnchorEl(null);
  const handleConfirm = () => {
    handleClose();
    onConfirmed && onConfirmed();
  };

  const handleTooltipOpen = () => setTooltipOpen(true);
  const handleTooltipClose = () => setTooltipOpen(false);
  const isTooltipOpen = tooltipOpen && !anchorEl; // do not show tooltip when popup is shown

  let button = text ? (
    <Button variant="contained" color="error" disabled={disabled} className={className} onClick={handleButtonClick} startIcon={icon ? <DeleteIcon /> : null}>
      {text}
    </Button>
  ) : (
    <IconButton disabled={disabled} className={className} sx={{ color: 'error.main' }} onClick={handleButtonClick}>
      <DeleteIcon />
    </IconButton>
  );

  if (tooltip) {
    button = (
      <Tooltip title={tooltip} open={isTooltipOpen} onOpen={handleTooltipOpen} onClose={handleTooltipClose}>
        {button}
      </Tooltip>
    );
  }

  return (
    <>
      {button}
      <Popper open={!!anchorEl} anchorEl={anchorEl} disablePortal={disablePortal} style={{ zIndex: 10000 }}>
        <ClickAwayListener onClickAway={handleClose}>
          <ConfirmPaper>
            <Typography>{confirmText}</Typography>
            <Button variant="contained" color="error" onClick={handleConfirm}>
              {'Supprimer'}
            </Button>
          </ConfirmPaper>
        </ClickAwayListener>
      </Popper>
    </>
  );
};

export default DeleteButton;
