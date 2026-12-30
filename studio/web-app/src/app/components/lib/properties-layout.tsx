import { ReactNode, FunctionComponent, PropsWithChildren, useState } from 'react';
import { styled } from '@mui/material/styles';
import Box from '@mui/material/Box';
import Typography from '@mui/material/Typography';
import Collapse from '@mui/material/Collapse';
import IconButton from '@mui/material/IconButton';
import ExpandMoreIcon from '@mui/icons-material/ExpandMore';
import ExpandLessIcon from '@mui/icons-material/ExpandLess';

const GroupRoot = styled('div')(({ theme }) => ({
  margin: theme.spacing(3),
  display: 'flex',
  flexDirection: 'column',
}));

const CollapsibleTitle = styled('div')({
  display: 'flex',
  flexDirection: 'row',
  alignItems: 'center',

  '&& > :not(:last-child)': {
    flex: 1,
  }
});

const ItemRoot = styled('div')(({ theme }) => ({
  margin: theme.spacing(1),
  display: 'flex',
  flexDirection: 'row',
  alignItems: 'center',
}));

/** Buttons at the top of a group */
export const GroupActions = styled('div')(({ theme }) => ({
  margin: theme.spacing(1),
  display: 'flex',
  flexDirection: 'row',
}));

export const Group: FunctionComponent<PropsWithChildren<{ title: ReactNode; collapse?: boolean; noTitleTypography?: boolean }>> = ({ title, collapse, noTitleTypography = false, children }) => {
  const [open, setOpen] = useState(true);

  const titleNode = noTitleTypography ? title : (<Typography variant="h6">{title}</Typography>);

  if(collapse) {
    return (
      <GroupRoot>
        <CollapsibleTitle>
          {titleNode}
          <IconButton onClick={() => setOpen(value => !value)}>
            {open ? <ExpandLessIcon /> : <ExpandMoreIcon />}
          </IconButton>
        </CollapsibleTitle>

        <Collapse in={open} timeout="auto" unmountOnExit>
          {children}
        </Collapse>
      </GroupRoot>
    );
  } else {
    return (
      <GroupRoot>
        {titleNode}
        {children}
      </GroupRoot>
    );
  }
};

export const Item: FunctionComponent<PropsWithChildren<{ title?: ReactNode; multiline?: boolean; noTitleTypography?: boolean }>> = ({ title, multiline = false, noTitleTypography = false, children }) => (
  <ItemRoot>
    {title && <ItemTitle multiline={multiline} noTypography={noTitleTypography}>{title}</ItemTitle>}

    {multiline ? (
      <Box sx={{ flex: 1, display: 'flex', flexDirection: 'column' }}>
        {children}
      </Box>
    ) : children}
  </ItemRoot>
);

const ItemTitle: FunctionComponent<PropsWithChildren<{ multiline: boolean; noTypography: boolean }>> = ({ multiline, noTypography, children }) => {
  const sx = { display: 'flex', width: 150, alignSelf: multiline ? 'flex-start' : undefined };

  return noTypography ? <Box sx={sx}>{children}</Box> : <Typography sx={sx}>{children}</Typography>;
};
