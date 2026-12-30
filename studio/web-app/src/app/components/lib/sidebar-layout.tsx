import { FunctionComponent } from 'react';
import { styled } from '@mui/material/styles';
import SvgIcon from '@mui/material/SvgIcon';
import List from '@mui/material/List';
import Divider from '@mui/material/Divider';
import ListItem from '@mui/material/ListItem';
import ListItemButton from '@mui/material/ListItemButton';
import ListItemText from '@mui/material/ListItemText';
import ListItemIcon from '@mui/material/ListItemIcon';
import IconButton from '@mui/material/IconButton';
import Tooltip from '@mui/material/Tooltip';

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

export const SideBarList = styled(List)({
  overflowY: 'auto',
  height: '100%',
});

export const SideBarDivider: FunctionComponent = () => <Divider sx={{ my: 2 }} />;

export const Section: FunctionComponent<SectionProps> = ({ title, icon, onClick }) => {
  const Icon = icon;

  return (
    <ListItemButton onClick={onClick}>
      <ListItemIcon>
        <Icon />
      </ListItemIcon>
      <ListItemText primary={title} slotProps={{ primary: { variant: 'h6' } }} />
    </ListItemButton>
  );
};

export const Item: FunctionComponent<ItemProps> = ({ title, icon, onClick, secondary }) => {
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
      <ListItemButton sx={{ pl: 8 }} onClick={onClick}>
        <ListItemIcon>
          <Icon />
        </ListItemIcon>
        <ListItemText primary={title} />
      </ListItemButton>
    </ListItem>
  );
};
