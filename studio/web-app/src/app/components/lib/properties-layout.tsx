import React, { ReactNode, FunctionComponent, PropsWithChildren, useState } from 'react';
import { makeStyles } from 'tss-react/mui';
import Typography from '@mui/material/Typography';
import Collapse from '@mui/material/Collapse';
import IconButton from '@mui/material/IconButton';
import ExpandMoreIcon from '@mui/icons-material/ExpandMore';
import ExpandLessIcon from '@mui/icons-material/ExpandLess';

const useStyles = makeStyles({ name: 'properties-layout' })((theme) => ({
  group: {
    margin: theme.spacing(3),
    display: 'flex',
    flexDirection: 'column',
  },
  collapsibleTitle: {
    display: 'flex',
    flexDirection: 'row',
    alignItems: 'center',

    '&& > :not(:last-child)': {
      flex: 1,
    }
  },
  item: {
    margin: theme.spacing(1),
    display: 'flex',
    flexDirection: 'row',
    alignItems: 'center',
  },
  itemTitle: {
    display: 'flex',
    width: 150,
  },
  multilineTitle: {
    alignSelf: 'flex-start'
  },
  multilineWrapper: {
    flex: 1,
    display: 'flex',
    flexDirection: 'column',
  }
}));

export const Group: FunctionComponent<PropsWithChildren<{ title: ReactNode; collapse?: boolean; noTitleTypography?: boolean }>> = ({ title, collapse, noTitleTypography = false, children }) => {
  const { classes } = useStyles();
  const [open, setOpen] = useState(true);

  const titleNode = noTitleTypography ? title : (<Typography variant="h6">{title}</Typography>);

  if(collapse) {
    return (
      <div className={classes.group}>
        <div className={classes.collapsibleTitle}>
          {titleNode}
          <IconButton onClick={() => setOpen(value => !value)}>
            {open ? <ExpandLessIcon /> : <ExpandMoreIcon />}
          </IconButton>
        </div>

        <Collapse in={open} timeout="auto" unmountOnExit>
          {children}
        </Collapse>
      </div>
    );
  } else {
    return (
      <div className={classes.group}>
        {titleNode}
        {children}
      </div>
    );
  }
};

export const Item: FunctionComponent<PropsWithChildren<{ title?: ReactNode; multiline?: boolean; noTitleTypography?: boolean }>> = ({ title, multiline = false, noTitleTypography = false, children }) => {
  const { classes, cx } = useStyles();
  const titleClass = cx(classes.itemTitle, multiline && classes.multilineTitle);

  return (
    <div className={classes.item}>
      {getTitleElement(titleClass, title, noTitleTypography)}

      {multiline ? (
        <div className={classes.multilineWrapper}>
          {children}
        </div>
      ) : children}
    </div>
  );
};

function getTitleElement(titleClass: string, title: ReactNode, noTitleTypography: boolean) {
  if (!title) {
    return null;
  }

  return noTitleTypography ? <div className={titleClass}>{title}</div> : <Typography className={titleClass}>{title}</Typography>
}

export const useComponentStyles = makeStyles()((theme) => ({
  component: {
    flex: 1,
  },
}));