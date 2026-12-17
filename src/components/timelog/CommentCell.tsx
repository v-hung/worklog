export interface CommentCellProps {
  comments: string[];
}

export function CommentCell({ comments }: CommentCellProps) {
  if (comments.length === 0) {
    return <span className="text-muted-foreground">—</span>;
  }

  return (
    <div className="flex flex-col gap-0.5 whitespace-pre-wrap">
      {comments.map((comment, index) => (
        <div key={`${index}-${comment}`} className="leading-snug">
          {comment}
        </div>
      ))}
    </div>
  );
}
