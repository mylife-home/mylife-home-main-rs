import React, { FunctionComponent, PropsWithChildren, ReactNode, useState } from 'react';
import { makeStyles } from 'tss-react/mui';
import SvgIcon from '@mui/material/SvgIcon';
import Badge from '@mui/material/Badge';
import Tooltip from '@mui/material/Tooltip';
import IconButton from '@mui/material/IconButton';
import Menu from '@mui/material/Menu';

const useStyles = makeStyles()((theme) => ({
  badgeIcon: {
    color: theme.palette.primary.main,
  },
}));

interface ToolbarIconButtonProps {
  title: ReactNode;
  icon: ReactNode;
  onClick: (event: React.MouseEvent<HTMLElement>) => void;
}

export const ToolbarIconButton: FunctionComponent<ToolbarIconButtonProps> = ({ title, icon, onClick }) => {
  return (
    <Tooltip title={title}>
      <IconButton onClick={onClick}>
        {icon}
      </IconButton>
    </Tooltip>
  );
};

type ToolbarMenuIconButtonProps = Omit<ToolbarIconButtonProps, 'onClick'>;

export const ToolbarMenuIconButton: FunctionComponent<PropsWithChildren<ToolbarMenuIconButtonProps>> = ({ children, ...props }) => {
  const [anchorEl, setAnchorEl] = useState<HTMLElement>(null);

  const handleClick = (event: React.MouseEvent<HTMLElement>) => {
    setAnchorEl(event.currentTarget);
  };

  const handleClose = () => {
    setAnchorEl(null);
  };

  return (
    <>
      <ToolbarIconButton {...props} onClick={handleClick} />

      <Menu
        anchorOrigin={{ vertical: 'bottom', horizontal: 'left' }}
        transformOrigin={{ vertical: 'top', horizontal: 'left' }}
        keepMounted
        anchorEl={anchorEl}
        open={!!anchorEl}
        onClose={handleClose}
        onClick={handleClose}
      >
        {children}
      </Menu>
    </>
  );
};

export const IconWithBadge: FunctionComponent<{ main: ReactNode, badge: ReactNode }> = ({ main, badge }) => {
  const { classes } = useStyles();

  return (
    <Badge badgeContent={badge} classes={{badge: classes.badgeIcon}}>
      {main}
    </Badge>
  );
};
