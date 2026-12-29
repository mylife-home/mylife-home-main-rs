import React, { FunctionComponent, PropsWithChildren } from 'react';
import { makeStyles } from 'tss-react/mui';

import Typography from '@mui/material/Typography';
import Link from '@mui/material/Link';

export const useLayoutStyles = makeStyles()((theme) => ({
  container: {
    margin: theme.spacing(3),
    display: 'flex',
    flexDirection: 'column',
  },
  item: {
    marginTop: theme.spacing(3),
  },
  fullHeight: {
    flex: 1,
  },
  link: {
    marginLeft: theme.spacing(3),
  },
}));

export const Container: FunctionComponent<PropsWithChildren<{ className?: string }>> = ({ className, children }) => {
  const { classes, cx } = useLayoutStyles();
  return <div className={cx(classes.container, className)}>{children}</div>;
};

export const Item: FunctionComponent<PropsWithChildren<{ fullHeight?: boolean }>> = ({ fullHeight = false, children }) => {
  const { classes, cx } = useLayoutStyles();
  return <div className={cx(classes.item, { [classes.fullHeight]: fullHeight })}>{children}</div>;
};

export const Section: FunctionComponent<{ title: string }> = ({ title }) => {
  const { classes } = useLayoutStyles();
  return (
    <Item>
      <Typography variant="h6">{title}</Typography>
    </Item>
  );
};

export const ItemLink: FunctionComponent<{ text: string; onClick: () => void }> = ({ text, onClick }) => {
  const { classes } = useLayoutStyles();
  return (
    <Item>
      <Link className={classes.link} component="button" variant="body1" onClick={onClick}>
        {text}
      </Link>
    </Item>
  );
};
