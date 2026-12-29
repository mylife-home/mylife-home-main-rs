import React, { FunctionComponent, PropsWithChildren } from 'react';
import { makeStyles } from 'tss-react/mui';
import SvgIcon from '@mui/material/SvgIcon';
import List from '@mui/material/List';
import Divider from '@mui/material/Divider';
import ListItem from '@mui/material/ListItem';
import ListItemButton from '@mui/material/ListItemButton';
import ListItemText from '@mui/material/ListItemText';
import ListItemIcon from '@mui/material/ListItemIcon';
import IconButton from '@mui/material/IconButton';
import Tooltip from '@mui/material/Tooltip';

const useStyles = makeStyles()((theme) => ({
  list: {
    overflowY: 'auto',
    height: '100%',
  },
  section: {},
  item: {
    paddingLeft: theme.spacing(8),
  },
  divider: {
    marginTop: theme.spacing(2),
    marginBottom: theme.spacing(2),
  },
}));

export interface BaseItemProps {
  title: string;
  icon: typeof SvgIcon;
  onClick: () => void;
}

export interface SectionProps extends BaseItemProps {}

export interface ItemProps extends BaseItemProps {
  secondary?: {
    tooltip: string;
    icon: typeof SvgIcon;
    onClick: () => void;
  };
}

export const SideBarList: FunctionComponent<PropsWithChildren<{ className?: string }>> = ({ className, children }) => {
  const { classes, cx } = useStyles();
  return <List className={cx(classes.list, className)}>{children}</List>;
};

export const SideBarDivider: FunctionComponent = () => {
  const { classes } = useStyles();
  return <Divider className={classes.divider} />;
};

export const Section: FunctionComponent<SectionProps> = ({ title, icon, onClick }) => {
  const { classes } = useStyles();
  const Icon = icon;

  return (
    <ListItemButton className={classes.section} onClick={onClick}>
      <ListItemIcon>
        <Icon />
      </ListItemIcon>
      <ListItemText primary={title} slotProps={{ primary: { variant: 'h6' } }} />
    </ListItemButton>
  );
};

export const Item: FunctionComponent<ItemProps> = ({ title, icon, onClick, secondary }) => {
  const { classes } = useStyles();
  const Icon = icon;
  const SecondaryIcon = secondary?.icon;

  return (
    <ListItem
      disablePadding
      secondaryAction={secondary && (
        <Tooltip title={secondary.tooltip}>
          <IconButton edge="end" onClick={secondary.onClick}>
            <SecondaryIcon />
          </IconButton>
        </Tooltip>
      )}
    >
      <ListItemButton className={classes.item} onClick={onClick}>
        <ListItemIcon>
          <Icon />
        </ListItemIcon>
        <ListItemText primary={title} />
      </ListItemButton>
    </ListItem>
  );
};
